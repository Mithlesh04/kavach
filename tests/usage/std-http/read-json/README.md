# std.http.read_json

`http.read_json<T>(request) -> T ! JsonError` decodes a request's JSON body into a `T`, as `json.decode<T>` does (2.12): a missing field takes its default or `none`, and a body that isn't the JSON of a `T` fails. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-an-order](basic-read-an-order.kav) | basic | positive | A record from a hand-made request |
| [inputs-default-field](inputs-default-field.kav) | inputs | positive | A field left out takes its default |
| [nest-in-a-handler](nest-in-a-handler.kav) | nest | positive | Inside a handler with `catch` |
| [chain-read-then-total](chain-read-then-total.kav) | chain | positive | A list read, mapped and summed |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Empty list and text, past ASCII, negative, `null` |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | Not JSON, empty, a number for a record |
| [recipes-check-an-order-before-taking-it](recipes-check-an-order-before-taking-it.kav) | recipes | positive | An order read, checked and taken or refused |
| [conformance: http-json-shares-types](../../../conformance/14-standard-library/http-json-shares-types.kav) | basic | positive | Covered by conformance: in a served handler |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
