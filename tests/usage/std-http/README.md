# std-http

Usage cases for `std.http`, HTTP clients and servers, and its submodules `std.http.h2`, `std.http.h3` and `std.http.hpack` ([spec 14.11](../../../docs/spec/14-standard-library/11-http/README.md)). Format: [format.md](../format.md).

Every case that uses the network has `Needs: net` and talks only to a server the same program starts on `127.0.0.1:0`; none prints an address or a port. A URL the client refuses fails before anything is sent, so those cases need no network. Cases that write a file do it inside a folder they make and remove. HTTP/3 and TLS servers need a certificate the spec gives none of, so their positive cases are not written. Of the submodules, only the parts whose results the spec or an RFC fixes without a certificate are covered: HPACK blocks, QPACK blocks, and HTTP/2 without TLS between a client and a server of the same program (`h2.request`, `h2.connect`, `h2.respond`, `h2.send_headers`, `h2.send_data`, `h2.send_trailers`). A `Request` made by hand, as a test of a handler makes one, needs no network.

`layout` cases come from the tool. The `forms`, `places` and `mix` tables at the top of the group cover many items at once, a row each; each item's README links its rows. `http.get3` has no server to talk to, so its cases run as tests given `Net = fake`, where QUIC can't connect.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.http.get` | [get/](get/README.md) | 19 (12 positive, 1 negative, 6 failure) | - |
| `std.http.post` | [post/](post/README.md) | 16 (12 positive, 1 negative, 3 failure) | - |
| `std.http.request` | [request/](request/README.md) | 18 (11 positive, 1 negative, 6 failure) | - |
| `std.http.get3` | [get3/](get3/README.md) | 4 (1 negative, 3 failure) | basic, inputs, nest, chain, edges, recipes: need a certificate |
| `std.http.open` | [open/](open/README.md) | 9 (5 positive, 1 negative, 3 failure) | - |
| `std.http.serve` | [serve/](serve/README.md) | 8 (7 positive, 1 negative) | - (nest, chain n/a) |
| `std.http.text` | [text/](text/README.md) | 12 (11 positive, 1 negative) | - |
| `std.http.json_response` | [json-response/](json-response/README.md) | 15 (14 positive, 1 negative) | - |
| `std.http.read_json` | [read-json/](read-json/README.md) | 14 (10 positive, 1 negative, 3 failure) | - |
| `std.http.get_json` | [get-json/](get-json/README.md) | 12 (11 positive, 1 negative) | - |
| `std.http.post_json` | [post-json/](post-json/README.md) | 9 (8 positive, 1 negative) | - |
| `std.http.percent_encode` | [percent-encode/](percent-encode/README.md) | 15 (14 positive, 1 negative) | - |
| `std.http.percent_decode` | [percent-decode/](percent-decode/README.md) | 20 (14 positive, 1 negative, 5 failure) | - |
| `std.http.form` | [form/](form/README.md) | 6 (4 positive, 1 negative, 1 failure) | inputs only in conformance |
| `std.http.websocket` | [websocket/](websocket/README.md) | 4 (3 positive, 1 negative) | inputs only in conformance |
| `std.http.events` | [events/](events/README.md) | 3 (2 positive, 1 negative) | inputs, edges: the spec doesn't give the `id:` line or an event without a name |
| `std.http.websocket_connect` | [websocket-connect/](websocket-connect/README.md) | 7 (3 positive, 1 negative, 3 failure) | - |
| `std.http.file` | [file/](file/README.md) | 5 (3 positive, 1 negative, 1 failure) | edges: the `content-type` of each extension (needs-spec) |
| `std.http.new_client` | [new-client/](new-client/README.md) | 9 (5 positive, 1 negative, 3 failure) | edges: HTTP/3 needs a certificate |
| `std.http.h2.request` | [h2-request/](h2-request/README.md) | 3 (2 positive, 1 negative) | inputs, nest, chain; fails only in conformance |
| `std.http.h2.respond` | [h2-respond/](h2-respond/README.md) | 7 (6 positive, 1 negative) | fails: the spec doesn't say |
| `std.http.h2.send_headers` | [h2-send-headers/](h2-send-headers/README.md) | 4 (3 positive, 1 negative) | fails: the spec doesn't say |
| `std.http.h2.send_data` | [h2-send-data/](h2-send-data/README.md) | 8 (6 positive, 2 negative) | fails: the spec doesn't say; a client's `send_data` after `h2.begin` |
| `std.http.h2.send_trailers` | [h2-send-trailers/](h2-send-trailers/README.md) | 3 (2 positive, 1 negative) | edges, fails: the spec doesn't say what the client sees of trailers |
| `std.http.h2.H2Client.going_away` | [h2-going-away/](h2-going-away/README.md) | 4 (3 positive, 1 negative) | - |
| `std.http.Request.headers_named` | [headers-named/](headers-named/README.md) | 14 (13 positive, 1 negative) | - |
| `std.http.Request.client_cert` | [client-cert/](client-cert/README.md) | 6 (5 positive, 1 negative) | edges: needs mutual TLS |
| `std.http.Request.query` | [query/](query/README.md) | 9 (8 positive, 1 negative) | - |
| `std.http.h3.encode` | [h3-encode/](h3-encode/README.md) | 2 (1 positive, 1 negative) | edges, recipes: the spec doesn't fix a QPACK block's bytes |
| `std.http.h3.decode` | [h3-decode/](h3-decode/README.md) | 2 (1 positive, 1 negative) | recipes; inputs and fails only in conformance |
| `std.http.hpack.encode` | [hpack-encode/](hpack-encode/README.md) | 9 (8 positive, 1 negative) | - |
| `std.http.hpack.decode` | [hpack-decode/](hpack-decode/README.md) | 3 (2 positive, 1 negative) | edges and fails only in conformance |
| `std.http.hpack.huffman` | [hpack-huffman/](hpack-huffman/README.md) | 3 (2 positive, 1 negative) | recipes; fails only in conformance |
| `stages`: 8 items | [stages-test-needs-uses.cases.toml](stages-test-needs-uses.cases.toml) | 8 (8 negative) | - |
| `stages`: `get`, `post`, `request` | [stages-fake-network.cases.toml](stages-fake-network.cases.toml) | 3 (3 positive) | - |
| `std.http.Request.body_chunks` | [body-chunks/](body-chunks/README.md) | 7 (6 positive, 1 negative), all `Known-bug: not built` | edges: an empty body (open question) |
| `forms`: 11 items | [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | 11 (11 positive) | - |
| `forms`: 11 items | [forms-named-by-use.cases.toml](forms-named-by-use.cases.toml) | 11 (11 positive) | - |
| `forms`: 11 items | [forms-network-named-arguments.cases.toml](forms-network-named-arguments.cases.toml) | 11 (11 positive) | - |
| `forms`: 11 items | [forms-network-named-by-use.cases.toml](forms-network-named-by-use.cases.toml) | 11 (11 positive) | - |
| `types`: 5 items | [types-the-response-it-gives.cases.toml](types-the-response-it-gives.cases.toml) | 5 (5 positive) | - |
| `places`: 9 items | [places-in-a-helper-with-uses-net.cases.toml](places-in-a-helper-with-uses-net.cases.toml) | 9 (9 positive) | - |
| `places`: 9 items | [places-in-a-spawned-task.cases.toml](places-in-a-spawned-task.cases.toml) | 9 (9 positive) | - |
| `places`: 6 items | [places-in-a-lambda.cases.toml](places-in-a-lambda.cases.toml) | 6 (6 positive) | - |
| `places`: 6 items | [places-in-a-module-constant.cases.toml](places-in-a-module-constant.cases.toml) | 6 (6 positive) | - |
| `places`: 11 items | [places-in-a-test-block.cases.toml](places-in-a-test-block.cases.toml) | 11 (11 positive) | - |
| `places`: 6 items | [places-in-a-handler-match-arm.cases.toml](places-in-a-handler-match-arm.cases.toml) | 6 (6 positive) | - |
| `mix`: 7 items | [mix-network-in-a-for-loop-with-match.cases.toml](mix-network-in-a-for-loop-with-match.cases.toml) | 7 (7 positive) | - |
| `mix`: 11 items | [mix-pure-in-a-loop-with-match.cases.toml](mix-pure-in-a-loop-with-match.cases.toml) | 11 (11 positive) | - |
| `mix`: 5 items | [mix-header-blocks-with-other-features.cases.toml](mix-header-blocks-with-other-features.cases.toml) | 12 (12 positive) | - |
| `nest`: 5 items | [nest-header-blocks.cases.toml](nest-header-blocks.cases.toml) | 5 (5 positive) | - |
| `chain`: 3 items | [chain-header-blocks.cases.toml](chain-header-blocks.cases.toml) | 3 (3 positive) | - |

## Open questions

- 14.11, 7.7: a bad URL written out in the code (`http.get("http://localhost:0/")`) fails with `BadUrl` only when the program runs, as the `fails-bad-urls` tables expect; the compiler doesn't check it. Proposed: keep it so, as a URL written out and one from outside then fail the same way; a checked URL can come later as a tagged literal (10.15).
