# std.http.get3

`http.get3(url, roots: String = "") -> Response ! HttpError` sends `GET url` over HTTP/3 (`https://` only), the server's certificate checked as `net.connect_quic` checks it. It gives the same `Response` and `HttpError` as `http.get`, and needs `Net` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/05-http3.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-without-net](misuse-without-net.kav) | misuse | negative | A `pub fn` without `uses Net` |
| [fails-bad-urls.cases.toml](fails-bad-urls.cases.toml) | fails | failure, 3 rows | URLs the client refuses before anything is sent |
| not written | basic, inputs, nest, chain, edges, recipes | | A positive case needs an HTTP/3 server with a certificate the client trusts; the spec gives no test certificate, and the internet is out of bounds |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.get3` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
