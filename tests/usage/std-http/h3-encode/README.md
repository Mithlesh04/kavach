# std.http.h3.encode

`h3.encode(headers) -> Bytes` gives a QPACK header block (RFC 9204) of `Header(name:, value:)`s, using the static table and literals only. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/05-http3.md)). The spec doesn't fix the bytes of a block, so the cases read it back with `h3.decode`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-round-trip](basic-round-trip.kav) | basic | positive | Encoded and decoded back, text past ASCII too |
| [misuse-a-dict-for-headers](misuse-a-dict-for-headers.kav) | misuse | negative | A dict where the list of headers goes |
| [conformance: qpack-reads-static-and-literal-fields](../../../conformance/14-standard-library/qpack-reads-static-and-literal-fields.kav) | chain | positive | Covered by conformance: encoded, then decoded |
| n/a | fails | | `encode` can't fail: every list of headers has a block |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
