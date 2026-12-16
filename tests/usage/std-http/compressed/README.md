# std.http.compressed

`http.compressed(r, response) -> Response` gives `response` with its body compressed in the format `r`'s `accept-encoding` weighs highest of `br`, `zstd` and `gzip`, or as it is when compressing can't help or isn't allowed. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)). No case prints a compressed size, which the spec doesn't fix.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-page-in-gzip](basic-a-page-in-gzip.kav) | basic | positive | A page compressed, and decoded again |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `compressed` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `compressed` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 9 rows | What `accept-encoding` says: one format, several, weights, a weight of 0, `*`, none of the three |
| [types-more.cases.toml](../types-more.cases.toml), row `compressed` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `compressed` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `compressed` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `compressed` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `compressed` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-more.cases.toml](../mix-more.cases.toml), row `a-format-counted-in-a-dict` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 11 rows | 1,023 and 1,024 bytes, types that are text and that aren't, a status, a coding already there, `no-transform` |
| [edges-the-headers-that-change](edges-the-headers-that-change.kav) | edges | positive | `content-length` left out, `etag` made weak |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `compressed` | misuse | negative, 1 row | refused when compiling |
| [recipes-a-long-list-sent-small](recipes-a-long-list-sent-small.kav) | recipes | positive | Read whole by `http.get`, and as it came by a client that asks for gzip |
| n/a | fails | | it can't fail: a response it can't compress is given back as it is |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
