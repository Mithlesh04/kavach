# kavach-toml/dependencies

`[dependencies]`: the packages a project uses, from a folder (`path`) or a git repository (`git`, with `tag`, `branch` or `rev`, and `dir`), each with the capabilities it is granted (`can`) and whether it may be unsafe ([10.12](../../../../docs/spec/10-modules-and-packages/12-dependencies.md)). The conformance tests in [10-modules](../../../conformance/10-modules/README.md) cover a path dependency and granting capabilities. The git cases say `needs = "net"`, so they run only in a throwaway container.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-unsafe-allowed](basic-unsafe-allowed.kav) | basic | positive | an unsafe dependency, allowed in its entry |
| [misuse-unsafe-not-allowed](misuse-unsafe-not-allowed.kav) | misuse | negative | an unsafe dependency its entry doesn't allow |
| [misuse-registry-version.cases.toml](misuse-registry-version.cases.toml) | misuse | negative, 3 rows | a version number: there is no registry yet |
| [misuse-git-source.cases.toml](misuse-git-source.cases.toml) | misuse | negative, 4 rows | unencrypted transports and a token in the URL |
| [misuse-git-dir.cases.toml](misuse-git-dir.cases.toml) | misuse | negative, 4 rows | a `dir` that starts with `/` or `-`, or has `..` |
| [misuse-device-name.cases.toml](misuse-device-name.cases.toml) | misuse | negative, 5 rows | a name Windows keeps for a device |
| [misuse-module-named-like-dependency](misuse-module-named-like-dependency.kav) | misuse | negative | a module in `src/` with a dependency's name |
| [misuse-two-packages-one-name](misuse-two-packages-one-name.kav) | misuse | negative | two different packages with one name |
| [misuse-unknown-key.cases.toml](misuse-unknown-key.cases.toml) | misuse | negative, 4 rows | keys an entry doesn't have |
| [misuse-two-git-refs.cases.toml](misuse-two-git-refs.cases.toml) | misuse | negative, 3 rows | two of `tag`, `branch` and `rev` in one entry |
| [misuse-name-not-lowercase.cases.toml](misuse-name-not-lowercase.cases.toml) | misuse | negative, 4 rows | a name that isn't lowercase letters, digits and `_` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 6 rows | a path entry as an inline table, dotted keys, at the top, with a literal string or a quoted name |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | path spellings, `can` with several capabilities or a part of one, `unsafe` written out |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | an entry as a `[dependencies.<name>]` table or an inline table with every key |
| [mix.matrix.toml](mix.matrix.toml) | mix | positive | a pure package and a granted one, with the project's default capabilities |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | short, long and underscored names; folders with a space, deep down or with a Unicode name |
| [recipes-shop-with-two-libraries](recipes-shop-with-two-libraries.kav) | recipes | positive | a shop with a pure pricing library and a receipts library that prints |
| [recipes-a-library-that-reads-the-environment](recipes-a-library-that-reads-the-environment.kav) | recipes | positive | a library granted only `Env` |
| [recipes-a-vendored-geometry-library](recipes-a-vendored-geometry-library.kav) | recipes | positive | a library in a vendor folder, its type never named |
| n/a | places | | already covered, linked not copied: a dependency's own `[dependencies]` is [syntax/package places-dependency-of-a-dependency](../../syntax/package/places-dependency-of-a-dependency.kav), a workspace member's is [syntax/workspace places-member-uses-a-member](../../syntax/workspace/places-member-uses-a-member.kav) |
| n/a | chain | | a dependency's own dependencies get at most what it was granted: the conformance test [dependencies-of-dependencies-get-no-more](../../../conformance/10-modules/dependencies-of-dependencies-get-no-more/src/main.kav) |
| n/a | types | | an entry is a table (10.12); a version number written as text is [misuse-registry-version](misuse-registry-version.cases.toml); another type isn't covered (group README) |
| n/a | fails | | entries are read when compiling, and a wrong one stops the build (10.12): nothing about them fails while running |
| n/a | layout | | TOML's own layout (spaces, comments, blank lines) is read by the TOML reader; the tool's layout variants rewrite Kavach code only |
| n/a | stages | | read when compiling, with the same errors at every stage; an error in dependency code never called is [syntax/package](../../syntax/package/stages-dependency-error-never-called.kav) |
