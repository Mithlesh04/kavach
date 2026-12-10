# std.http.hpack.encode

`hpack.encode(headers) -> Bytes` gives an HPACK block (RFC 7541) for each `Header(name:, value:)`, names in lower case: a header the static table holds whole is its index, one whose name it holds is that index and the value, and text is Huffman-coded where that is shorter. It adds nothing to the dynamic table and needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/04-http2.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-whole-static-entries](basic-whole-static-entries.kav) | basic | positive | Three whole static entries, one byte each |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | The first and last whole entries, two statuses, a longer path, a name in capitals |
| [misuse-header-lines-as-text](misuse-header-lines-as-text.kav) | misuse | negative | Header lines as text |
| [recipes-measure-what-compression-saves](recipes-measure-what-compression-saves.kav) | recipes | positive | A response's headers are smaller as a block than as text lines |
| [conformance: hpack-encodes-with-huffman-and-the-static-table](../../../conformance/14-standard-library/hpack-encodes-with-huffman-and-the-static-table.kav) | inputs | positive | Covered by conformance: names from the static table, Huffman codes, empty and long values |
| [conformance: hpack-decodes-rfc-examples](../../../conformance/14-standard-library/hpack-decodes-rfc-examples.kav) | chain | positive | Covered by conformance: encoded, then decoded |
| n/a | fails | | `encode` can't fail: every list of headers has a block |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
