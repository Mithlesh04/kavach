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
| n/a | stages | | read when compiling, with the same errors at every stage; an error in dependency code never called is [syntax/package](../../syntax/package/stages-dependency-error-never-called.kav) |
