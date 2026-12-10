# std.http.json_response

`http.json_response(status, value) -> Response` makes a response whose body is the `Json` value `value` as JSON text, with `content-type: application/json`. A typed value goes in through `json.of`. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-answer-with-a-number](basic-answer-with-a-number.kav) | basic | positive | A 201 with the JSON of 7 |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A list, text and a bool through `json.of`, and a list literal as `Json` |
| [inputs-a-record-through-json-of](inputs-a-record-through-json-of.kav) | inputs | positive | A record through `json.of` |
| [nest-status-in-a-condition](nest-status-in-a-condition.kav) | nest | positive | Chosen inside an `if` |
| [chain-body-to-decoded-list](chain-body-to-decoded-list.kav) | chain | positive | Body to text, decoded, summed |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Empty list and text, past ASCII, the largest Int, `none` |
| [misuse-status-as-text](misuse-status-as-text.kav) | misuse | negative | Text where the status goes |
| [recipes-answer-an-order-or-an-error](recipes-answer-an-order-or-an-error.kav) | recipes | positive | A JSON receipt with 201, or a JSON message with 400 |
| [conformance: http-json-response-takes-a-json-value](../../../conformance/14-standard-library/http-json-response-takes-a-json-value.kav) | misuse | negative | Covered by conformance: a record where `Json` goes |
| n/a | fails | | `json_response` can't fail: it builds a value |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
