# std.http.h3.encode

`h3.encode(headers) -> Bytes` gives a QPACK header block (RFC 9204) of `Header(name:, value:)`s, using the static table and literals only. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/05-http3.md)). The spec doesn't fix the bytes of a block, so the cases read it back with `h3.decode`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-round-trip](basic-round-trip.kav) | basic | positive | Encoded and decoded back, text past ASCII too |
| [misuse-a-dict-for-headers](misuse-a-dict-for-headers.kav) | misuse | negative | A dict where the list of headers goes |
| [conformance: qpack-reads-static-and-literal-fields](../../../conformance/14-standard-library/qpack-reads-static-and-literal-fields.kav) | chain | positive | Covered by conformance: encoded, then decoded |
| n/a | fails | | `encode` can't fail: every list of headers has a block |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `h3.encode` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `h3.encode` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-module-constant.cases.toml](../places-in-a-module-constant.cases.toml), row `h3.encode` | places | positive, 1 row | working out a module constant before `main` |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `h3.encode` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `h3.encode` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-header-blocks-with-other-features.cases.toml](../mix-header-blocks-with-other-features.cases.toml), row `h3-encode-from-a-record-method` | mix | positive, 1 row | with records, module constants, dicts, tasks, `catch` and unions |
| [nest-header-blocks.cases.toml](../nest-header-blocks.cases.toml), row `h3.encode` | nest | positive, 1 row | inside a larger expression |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | a list literal, a variable, a list built from a dict, two lists joined |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | no headers, an empty value, text past ASCII, a long value, a static name, one name twice |
| [recipes-pack-a-response-head](recipes-pack-a-response-head.kav) | recipes | positive | a response head packed, then read for its status and type |
| [recipes-a-request-head-from-a-record](recipes-a-request-head-from-a-record.kav) | recipes | positive | a request head packed from a record and shown decoded |
| [recipes-a-head-from-a-dict-and-back](recipes-a-head-from-a-dict-and-back.kav) | recipes | positive | a head kept in a dict, encoded, and decoded to the same dict |
| n/a | types | | it takes a `[Header]` and gives `Bytes`; no other type goes in, and it has no type parameter |
