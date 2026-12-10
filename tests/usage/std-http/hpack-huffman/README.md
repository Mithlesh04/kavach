# std.http.hpack.huffman

`hpack.huffman(data) -> Bytes ! HpackError` decodes Huffman-coded text (RFC 7541 appendix B), the code HPACK and QPACK use. Padding that isn't the start of the end-of-string code fails with `Malformed`. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/04-http2.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-decode-a-host-name](basic-decode-a-host-name.kav) | basic | positive | RFC 7541's `www.example.com` |
| [inputs-a-code-from-a-response](inputs-a-code-from-a-response.kav) | inputs | positive | The code from a variable: `no-cache` from RFC 7541 C.4.2 |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [conformance: hpack-broken-blocks-are-malformed](../../../conformance/14-standard-library/hpack-broken-blocks-are-malformed.kav) | fails | failure | Covered by conformance: padding of zeros, good padding |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
