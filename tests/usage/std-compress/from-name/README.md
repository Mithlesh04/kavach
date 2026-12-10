# std.compress.from_name

`compress.from_name(name: String) -> Format?`: the format an HTTP header name stands for, `gzip` (or `x-gzip`), `deflate`, `zstd`, `br` or `lz4`, in any case; `none` for any other. Spec [14.21](../../../../docs/spec/14-standard-library/21-compress.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-gzip](basic-gzip.kav) | basic | positive | `gzip` |
| [forms-named-argument](forms-named-argument.kav) | forms | positive | `name:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-header-value](inputs-a-header-value.kav) | inputs | positive | a variable, a list item |
| n/a | types | | takes a `String` and gives a `Format?` |
| [nest-inside-encode](nest-inside-encode.kav) | nest | positive | with a default, inside `encode` |
| [chain-from-an-accept-encoding-header](chain-from-an-accept-encoding-header.kav) | chain | positive | `split`, then `map` |
| [places-a-module-constant](places-a-module-constant.kav) | places | positive | a module constant with a default |
| [mix-if-let](mix-if-let.kav) | mix | positive | with `if let` |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 6 rows | `?.` with examples, `match` with a `none` arm, counts in a dict, an optional record field, `fail`, spawned tasks |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | capitals and mixed case |
| [misuse-the-optional-left-unhandled](misuse-the-optional-left-unhandled.kav) | misuse | negative | `Format?` where `Format` goes |
| n/a | fails | | never fails: an unknown name gives `none` |
| [recipes-pick-from-accept-encoding](recipes-pick-from-accept-encoding.kav) | recipes | positive | the first known format of a header |
| [recipes-read-by-content-encoding](recipes-read-by-content-encoding.kav) | recipes | positive | a body read by its Content-Encoding header, missing or unknown |
| [recipes-count-encodings-in-a-log](recipes-count-encodings-in-a-log.kav) | recipes | positive | encoding names counted by format, unknown ones kept apart |
| n/a | stages | | no `require` and no sized result: the result is the same whether its values are known while compiling or worked out while running |

Every name and unknown names: conformance [compress-names-from-headers](../../../conformance/14-standard-library/compress-names-from-headers.kav).
