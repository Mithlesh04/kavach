# std.http.h3.decode

`h3.decode(block) -> [Header] ! H3Error` reads a QPACK header block (RFC 9204) that uses the static table and literals only. A block that needs a dynamic table fails with `Protocol(reason)`, as Kavach announces a dynamic table of size 0. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/05-http3.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-static-field](basic-one-static-field.kav) | basic | positive | One field line naming static entry 17, `:method: GET` |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [conformance: qpack-reads-static-and-literal-fields](../../../conformance/14-standard-library/qpack-reads-static-and-literal-fields.kav) | inputs | positive | Covered by conformance: a literal value with a static name, Huffman codes |
| [conformance: qpack-reads-static-and-literal-fields](../../../conformance/14-standard-library/qpack-reads-static-and-literal-fields.kav) | fails | failure | Covered by conformance: a block that needs a dynamic table |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
