# std.http.hpack.encode

`hpack.encode(headers) -> Bytes` gives an HPACK block (RFC 7541) for each `Header(name:, value:)`, names in lower case: a header the static table holds whole is its index, one whose name it holds is that index and the value, and text is Huffman-coded where that is shorter. It adds nothing to the dynamic table and needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/04-http2.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-static-entries](basic-whole-static-entries.kav) | basic | positive | Three whole static entries, one byte each |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | The first and last whole entries, two statuses, a longer path, a name in capitals |
| [misuse-header-lines-as-text](misuse-header-lines-as-text.kav) | misuse | negative | Header lines as text |
| [recipes-measure-what-compression-saves](recipes-measure-what-compression-saves.kav) | recipes | positive | A response's headers are smaller as a block than as text lines |
| [recipes-the-size-of-each-request-head](recipes-the-size-of-each-request-head.kav) | recipes | positive | The block size of a GET for three paths |
| [recipes-names-come-back-in-lower-case](recipes-names-come-back-in-lower-case.kav) | recipes | positive | Names come back in lower case, values as they were |
| [conformance: hpack-encodes-with-huffman-and-the-static-table](../../../conformance/14-standard-library/hpack-encodes-with-huffman-and-the-static-table.kav) | inputs | positive | Covered by conformance: names from the static table, Huffman codes, empty and long values |
| [conformance: hpack-decodes-rfc-examples](../../../conformance/14-standard-library/hpack-decodes-rfc-examples.kav) | chain | positive | Covered by conformance: encoded, then decoded |
| n/a | fails | | `encode` can't fail: every list of headers has a block |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `hpack.encode` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `hpack.encode` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-module-constant.cases.toml](../places-in-a-module-constant.cases.toml), row `hpack.encode` | places | positive, 1 row | working out a module constant before `main` |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `hpack.encode` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `hpack.encode` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-header-blocks-with-other-features.cases.toml](../mix-header-blocks-with-other-features.cases.toml), rows `encode-in-a-record-method`, `encode-in-a-module-constant`, `encode-from-a-dict-in-a-for-loop`, `encode-in-tasks-waited-in-order` | mix | positive, 4 rows | with records, module constants, dicts, tasks, `catch` and unions |
| [nest-header-blocks.cases.toml](../nest-header-blocks.cases.toml), row `hpack.encode` | nest | positive, 1 row | inside a larger expression |
| n/a | types | | it takes a `[Header]` and gives `Bytes`; no other type goes in, and it has no type parameter |
