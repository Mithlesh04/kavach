# std.http.h3.decode

`h3.decode(block) -> [Header] ! H3Error` reads a QPACK header block (RFC 9204) that uses the static table and literals only. A block that needs a dynamic table fails with `Protocol(reason)`, as Kavach announces a dynamic table of size 0. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/05-http3.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-static-field](basic-one-static-field.kav) | basic | positive | One field line naming static entry 17, `:method: GET` |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [conformance: qpack-reads-static-and-literal-fields](../../../conformance/14-standard-library/qpack-reads-static-and-literal-fields.kav) | inputs | positive | Covered by conformance: a literal value with a static name, Huffman codes |
| [conformance: qpack-reads-static-and-literal-fields](../../../conformance/14-standard-library/qpack-reads-static-and-literal-fields.kav) | fails | failure | Covered by conformance: a block that needs a dynamic table |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `h3.decode` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `h3.decode` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-module-constant.cases.toml](../places-in-a-module-constant.cases.toml), row `h3.decode` | places | positive, 1 row | working out a module constant before `main` |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `h3.decode` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `h3.decode` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-header-blocks-with-other-features.cases.toml](../mix-header-blocks-with-other-features.cases.toml), rows `h3-decode-into-optional-and-default-fields`, `h3-decode-in-tasks-waited-in-order` | mix | positive, 2 rows | with records, module constants, dicts, tasks, `catch` and unions |
| [nest-header-blocks.cases.toml](../nest-header-blocks.cases.toml), row `h3.decode` | nest | positive, 1 row | inside a larger expression |
| [chain-header-blocks.cases.toml](../chain-header-blocks.cases.toml), row `h3.decode` | chain | positive, 1 row | its result feeds the next calls |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | no field lines, static entries 1 and 98, one entry twice |
| [recipes-route-a-request-head](recipes-route-a-request-head.kav) | recipes | positive | request heads routed by method and path |
| [recipes-every-cookie-of-a-response](recipes-every-cookie-of-a-response.kav) | recipes | positive | both `set-cookie` headers of a decoded head, in order |
| [recipes-check-the-content-length](recipes-check-the-content-length.kav) | recipes | positive | a body checked against the decoded `content-length` |
| n/a | types | | it takes `Bytes` and gives a `[Header]` or an `H3Error`; no other type goes in, and it has no type parameter |
