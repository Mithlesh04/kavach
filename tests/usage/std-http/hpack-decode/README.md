# std.http.hpack.decode

`hpack.decode(block, table) -> Decoded ! HpackError` reads an HPACK block (RFC 7541) with the table of the blocks before it, and gives `Decoded(headers: [Header], table: HeaderTable)`: the headers and the table for the next block. `hpack.new_table(limit)` makes the first, empty table (HTTP/2 starts with 4096 bytes). A broken block fails with `Malformed(reason)`. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/04-http2.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-indexed-field](basic-one-indexed-field.kav) | basic | positive | One byte naming a whole static entry; the table stays empty |
| [misuse-without-a-table](misuse-without-a-table.kav) | misuse | negative | The table left out |
| [recipes-read-two-request-heads](recipes-read-two-request-heads.kav) | recipes | positive | RFC 7541 C.3: the second head read through the table the first filled |
| [recipes-check-a-request-head-is-complete](recipes-check-a-request-head-is-complete.kav) | recipes | positive | missing pseudo-headers named; a block with index 0 is broken |
| [recipes-an-entry-only-the-table-knows](recipes-an-entry-only-the-table-knows.kav) | recipes | positive | index 62 read through the table, broken with a new one |
| [conformance: hpack-decodes-rfc-examples](../../../conformance/14-standard-library/hpack-decodes-rfc-examples.kav) | edges | positive | Covered by conformance: Huffman codes, entries dropped when the table is full |
| [conformance: hpack-broken-blocks-are-malformed](../../../conformance/14-standard-library/hpack-broken-blocks-are-malformed.kav) | fails | failure | Covered by conformance: index 0, an index past both tables, a literal cut off |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `hpack.decode` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `hpack.decode` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `hpack.decode` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `hpack.decode` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-header-blocks-with-other-features.cases.toml](../mix-header-blocks-with-other-features.cases.toml), rows `decode-with-the-table-carried-in-a-loop`, `decode-caught-with-return`, `decode-into-a-dict-printed-whole` | mix | positive, 3 rows | with records, module constants, dicts, tasks, `catch` and unions |
| [nest-header-blocks.cases.toml](../nest-header-blocks.cases.toml), row `hpack.decode` | nest | positive, 1 row | inside a larger expression |
| [chain-header-blocks.cases.toml](../chain-header-blocks.cases.toml), row `hpack.decode` | chain | positive, 1 row | its result feeds the next calls |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a block in a variable or from `hpack.encode`, a table in a variable, of no bytes, or left by the block before |
| [types-decoded-and-its-table](types-decoded-and-its-table.kav) | types | positive | `Bytes` and a `HeaderTable` in, a `Decoded` with `[Header]` and the next `HeaderTable` out |
