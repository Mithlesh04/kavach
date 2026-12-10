# std.http.hpack.huffman

`hpack.huffman(data) -> Bytes ! HpackError` decodes Huffman-coded text (RFC 7541 appendix B), the code HPACK and QPACK use. Padding that isn't the start of the end-of-string code fails with `Malformed`. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/04-http2.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-decode-a-host-name](basic-decode-a-host-name.kav) | basic | positive | RFC 7541's `www.example.com` |
| [inputs-a-code-from-a-response](inputs-a-code-from-a-response.kav) | inputs | positive | The code from a variable: `no-cache` from RFC 7541 C.4.2 |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [conformance: hpack-broken-blocks-are-malformed](../../../conformance/14-standard-library/hpack-broken-blocks-are-malformed.kav) | fails | failure | Covered by conformance: padding of zeros, good padding |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `hpack.huffman` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `hpack.huffman` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-module-constant.cases.toml](../places-in-a-module-constant.cases.toml), row `hpack.huffman` | places | positive, 1 row | working out a module constant before `main` |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `hpack.huffman` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `hpack.huffman` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-header-blocks-with-other-features.cases.toml](../mix-header-blocks-with-other-features.cases.toml), rows `huffman-in-tasks-waited-in-order`, `huffman-on-a-union-payload` | mix | positive, 2 rows | with records, module constants, dicts, tasks, `catch` and unions |
| [nest-header-blocks.cases.toml](../nest-header-blocks.cases.toml), row `hpack.huffman` | nest | positive, 1 row | inside a larger expression |
| [chain-header-blocks.cases.toml](../chain-header-blocks.cases.toml), row `hpack.huffman` | chain | positive, 1 row | its result feeds the next calls |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | no bytes, one character, digits, words, a URL, all from RFC 7541 |
| [recipes-read-coded-response-values](recipes-read-coded-response-values.kav) | recipes | positive | RFC 7541 C.6.1's coded values shown as header lines |
| [recipes-what-huffman-saves](recipes-what-huffman-saves.kav) | recipes | positive | RFC 7541 C.4's values: bytes coded and as text |
| [recipes-read-a-date-and-an-encoding](recipes-read-a-date-and-an-encoding.kav) | recipes | positive | a coded date taken apart, a coded encoding given to `std.compress` |
| n/a | types | | it takes `Bytes` and gives `Bytes` or an `HpackError`; no other type goes in, and it has no type parameter |
