# std.http.get3

`http.get3(url, roots: String = "") -> Response ! HttpError` sends `GET url` over HTTP/3 (`https://` only), the server's certificate checked as `net.connect_quic` checks it. It gives the same `Response` and `HttpError` as `http.get`, and needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/05-http3.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-without-net](misuse-without-net.kav) | misuse | negative | A `pub fn` without `uses Net` |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 3 rows | URLs the client refuses before anything is sent |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.get3` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [basic-on-the-fake-network](basic-on-the-fake-network.kav) | basic | positive | in a test given `Net = fake`, QUIC can't connect: a `Network` error |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | every argument by name with `roots:`, the function named by `use` |
| [places-in-a-helper-with-uses-net](places-in-a-helper-with-uses-net.kav) | places | positive | in a helper that says `uses Net`, called from a test |
| [mix-each-url-in-a-loop-with-match](mix-each-url-in-a-loop-with-match.kav) | mix | positive | a `for` loop over URLs, a `match` naming each error |
| n/a | inputs, types, nest, chain, edges, recipes | | an answer needs an HTTP/3 server with a certificate the client trusts; the spec gives no test certificate and the internet is out of bounds, and under `Net = fake` every URL fails the same way ([basic](basic-on-the-fake-network.kav)); the `Response` it would give is `http.get`'s |
