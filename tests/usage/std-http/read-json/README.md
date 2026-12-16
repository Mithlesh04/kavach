# std.http.read_json

`http.read_json<T>(request) -> T ! JsonError` decodes a request's JSON body into a `T`, as `json.decode<T>` does (2.12): a missing field takes its default or `none`, and a body that isn't the JSON of a `T` fails. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-an-order](basic-read-an-order.kav) | basic | positive | A record from a hand-made request |
| [inputs-default-field](inputs-default-field.kav) | inputs | positive | A field left out takes its default |
| [nest-in-a-handler](nest-in-a-handler.kav) | nest | positive | Inside a handler with `catch` |
| [chain-read-then-total](chain-read-then-total.kav) | chain | positive | A list read, mapped and summed |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Empty list and text, past ASCII, negative, `null` |
| [edges-fields-it-lacks.cases.toml](edges-fields-it-lacks.cases.toml) | edges | positive, 3 rows | Unknown fields skipped: in the body's object, in a list, a misspelled one |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [misuse-unknown-given](misuse-unknown-given.kav) | misuse | negative | `unknown:` is `json.decode`'s argument |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 3 rows | Not JSON, empty, a number for a record |
| [recipes-check-an-order-before-taking-it](recipes-check-an-order-before-taking-it.kav) | recipes | positive | An order read, checked and taken or refused |
| [recipes-validate-a-signup](recipes-validate-a-signup.kav) | recipes | positive | Every problem with a signup listed: 201, 422 or 400 |
| [recipes-tally-a-batch-of-orders](recipes-tally-a-batch-of-orders.kav) | recipes | positive | A list of orders tallied into a dict, answered as JSON |
| [recipes-a-strict-endpoint-beside-a-lenient-one](recipes-a-strict-endpoint-beside-a-lenient-one.kav) | recipes | positive | One endpoint skips unknown fields, the other refuses them |
| [conformance: http-json-shares-types](../../../conformance/14-standard-library/http-json-shares-types.kav) | basic | positive | Covered by conformance: in a served handler |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `read_json` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `read_json` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `read_json` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-in-a-handler-match-arm.cases.toml](../places-in-a-handler-match-arm.cases.toml), row `read_json` | places | positive, 1 row | in a `match` arm of a handler |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `read_json` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 7 rows | a record with defaults, `Invalid` matched in `catch`, `ok` with a guard, `if let` and `?.`, a dict with `continue`, a generic fallback, tasks waited in order |
| [types.cases.toml](types.cases.toml) | types | positive, 9 rows | the body decoded into optional fields, nested records, lists, dicts, variants, base64 bytes, a float, `Int?` |
