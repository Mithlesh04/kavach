# std.http.hpack.decode

`hpack.decode(block, table) -> Decoded ! HpackError` reads an HPACK block (RFC 7541) with the table of the blocks before it, and gives `Decoded(headers: [Header], table: HeaderTable)`: the headers and the table for the next block. `hpack.new_table(limit)` makes the first, empty table (HTTP/2 starts with 4096 bytes). A broken block fails with `Malformed(reason)`. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/04-http2.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-indexed-field](basic-one-indexed-field.kav) | basic | positive | One byte naming a whole static entry; the table stays empty |
| [misuse-without-a-table](misuse-without-a-table.kav) | misuse | negative | The table left out |
| [recipes-read-two-request-heads](recipes-read-two-request-heads.kav) | recipes | positive | RFC 7541 C.3: the second head read through the table the first filled |
| [conformance: hpack-decodes-rfc-examples](../../../conformance/14-standard-library/hpack-decodes-rfc-examples.kav) | edges | positive | Covered by conformance: Huffman codes, entries dropped when the table is full |
| [conformance: hpack-broken-blocks-are-malformed](../../../conformance/14-standard-library/hpack-broken-blocks-are-malformed.kav) | fails | failure | Covered by conformance: index 0, an index past both tables, a literal cut off |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
