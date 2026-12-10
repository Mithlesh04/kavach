# std.http.Request.client_cert

`r.client_cert: ClientCert?` holds, with mutual TLS, the names on the certificate the client showed (`conn.client_cert()`, 14.10), for allowing callers by name; `none` otherwise, and `none` for a request made by hand unless it is given. It is set by the server on HTTP/1.1, HTTP/2 and HTTP/3. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md) and [std.net.Connection.client_cert](../../std-net/client-cert/README.md).

Mutual TLS needs certificates, which the spec gives no case, so a served request is checked only on plain HTTP, where it is `none`; the names themselves are given by hand, as a test of a handler gives them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-none-for-a-request-made-by-hand](basic-none-for-a-request-made-by-hand.kav) | basic | positive | `none` by default |
| [forms-read-through-with-a-default](forms-read-through-with-a-default.kav) | forms | positive | `?.common_name ?? "anonymous"`, with names and without |
| n/a | layout | | made by the tool from the other cases |
| [inputs-names-given-by-hand](inputs-names-given-by-hand.kav) | inputs | positive | DNS and URI names given to a request |
| n/a | types | | it is a `ClientCert?`; used as a `ClientCert` it is a misuse case |
| n/a | nest | | shown in the places case, inside a template |
| n/a | chain | | shown in the recipe: `uris`, then `any` |
| [places-a-handler-on-plain-http](places-a-handler-on-plain-http.kav) | places | positive | `none` in a handler on plain HTTP |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 4 rows | a dict lookup through `?.`, `if let` with a lambda, a `match` with `none` and a guard, a record with a field that may be left out |
| n/a | edges | | the names of a real certificate need mutual TLS (see above) |
| n/a | fails | | it is a field: reading it never fails |
| [misuse-an-optional-as-names](misuse-an-optional-as-names.kav) | misuse | negative | the `ClientCert?` used as a `ClientCert` |
| [recipes-allow-callers-by-spiffe-id](recipes-allow-callers-by-spiffe-id.kav) | recipes | positive | a handler that allows one SPIFFE id, tested by hand |
| [recipes-a-permission-table-by-caller](recipes-a-permission-table-by-caller.kav) | recipes | positive | a table of the paths each SPIFFE id may call, tested by hand |
| [recipes-name-the-caller-in-a-json-answer](recipes-name-the-caller-in-a-json-answer.kav) | recipes | positive | a whoami answer in JSON: anonymous on plain HTTP |
| n/a | stages | | no stage changes the result |
