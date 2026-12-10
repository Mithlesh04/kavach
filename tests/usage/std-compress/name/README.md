# std.compress.Format.name

`format.name() -> String`: the format's name in a header: `gzip`, `deflate`, `zstd`, `br`, `lz4`. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-brotli-is-br](basic-brotli-is-br.kav) | basic | positive | `br` |
| n/a | forms | | a method with no arguments: one way to call it |
| n/a | layout | | made by the tool from other cases |
| n/a | inputs | | it takes no arguments; the format is the value it is called on (edges) |
| n/a | types | | called on a `Format`, gives a `String` |
| [nest-in-a-header-line](nest-in-a-header-line.kav) | nest | positive | inside interpolation |
| [chain-name-and-back](chain-name-and-back.kav) | chain | positive | `name`, then `from_name` |
| [places-inside-a-lambda](places-inside-a-lambda.kav) | places | positive | in a lambda given to `map` |
| [mix-a-dict-of-headers](mix-a-dict-of-headers.kav) | mix | positive | the value in a dict |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 5 rows | a record method with `?.`, guarded `match`, a module constant, computed dict keys, `while` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | every format |
| [misuse-an-argument](misuse-an-argument.kav) | misuse | negative | an argument given |
| n/a | fails | | never fails |
| [recipes-the-response-headers](recipes-the-response-headers.kav) | recipes | positive | a response's headers |
| [recipes-an-access-log-line](recipes-an-access-log-line.kav) | recipes | positive | an access-log line from an optional format |
| [recipes-our-preference-against-theirs](recipes-our-preference-against-theirs.kav) | recipes | positive | the server's preferred format the client offers |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |
