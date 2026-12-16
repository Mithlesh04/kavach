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
| `std.http.Request.body_chunks` | [body-chunks/](body-chunks/README.md) | 7 (6 positive, 1 negative) | edges: an empty body (open question) |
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
| `std.http.post_form` | [post-form/](post-form/README.md) | 12 (12 positive) | - |
| `std.http.query_text` | [query-text/](query-text/README.md) | 14 (14 positive) | - |
| `std.http.post_multipart` | [post-multipart/](post-multipart/README.md) | 11 (11 positive) | - |
| `std.http.form_fields` | [form-fields/](form-fields/README.md) | 16 (11 positive, 5 failure) | - |
| `std.http.parse_url` | [parse-url/](parse-url/README.md) | 36 (25 positive, 11 failure) | - |
| `std.http.WebSocket.heard_ms` | [heard-ms/](heard-ms/README.md) | 3 (3 positive) | - |
| `std.http.decoded_body` | [decoded-body/](decoded-body/README.md) | 17 (12 positive, 5 failure) | - |
| `std.http.set_cookie` | [set-cookie/](set-cookie/README.md) | 29 (15 positive, 14 failure) | - |
| `std.http.cache_control` | [cache-control/](cache-control/README.md) | 14 (14 positive) | - |
| `std.http.not_modified` | [not-modified/](not-modified/README.md) | 14 (14 positive) | - |
| `std.http.send_file` | [send-file/](send-file/README.md) | 16 (13 positive, 1 negative, 2 failure) | - |
| `std.http.from_dir` | [from-dir/](from-dir/README.md) | 24 (24 positive) | edges |
| `std.http.preflight` | [preflight/](preflight/README.md) | 16 (16 positive) | - |
| `std.http.with_cors` | [with-cors/](with-cors/README.md) | 13 (13 positive) | - |
| `std.http.test_server` | [test-server/](test-server/README.md) | 9 (8 positive, 1 failure) | - |
| `std.http.event_source` | [event-source/](event-source/README.md) | 21 (17 positive, 4 failure) | edges |
| `std.http.EventSource.last_id` | [last-id/](last-id/README.md) | 6 (6 positive) | - |
| `std.http.retry_after` | [retry-after/](retry-after/README.md) | 17 (17 positive) | - |
| `std.http.proxy_from_env` | [proxy-from-env/](proxy-from-env/README.md) | 13 (11 positive, 2 negative) | - |
| `forms`: 10 items | [forms-helpers-named-arguments.cases.toml](forms-helpers-named-arguments.cases.toml) | 10 (10 positive) | - |
| `forms`: 10 items | [forms-helpers-named-by-use.cases.toml](forms-helpers-named-by-use.cases.toml) | 10 (10 positive) | - |
| `forms`: 4 items | [forms-helpers-network-named-arguments.cases.toml](forms-helpers-network-named-arguments.cases.toml) | 4 (4 positive) | - |
| `forms`: 4 items | [forms-helpers-network-named-by-use.cases.toml](forms-helpers-network-named-by-use.cases.toml) | 4 (4 positive) | - |
| `types`: 10 items | [types-helpers.cases.toml](types-helpers.cases.toml) | 10 (10 positive) | - |
| `types`: 6 items | [types-helpers-network.cases.toml](types-helpers-network.cases.toml) | 6 (6 positive) | - |
| `types`: 2 items | [types-helpers-files.cases.toml](types-helpers-files.cases.toml) | 2 (2 positive) | - |
| `nest`: 10 items | [nest-helpers.cases.toml](nest-helpers.cases.toml) | 10 (10 positive) | - |
| `nest`: 6 items | [nest-helpers-network.cases.toml](nest-helpers-network.cases.toml) | 6 (6 positive) | - |
| `nest`: 2 items | [nest-helpers-files.cases.toml](nest-helpers-files.cases.toml) | 2 (2 positive) | - |
| `chain`: 10 items | [chain-helpers.cases.toml](chain-helpers.cases.toml) | 10 (10 positive) | - |
| `chain`: 6 items | [chain-helpers-network.cases.toml](chain-helpers-network.cases.toml) | 6 (6 positive) | - |
| `chain`: 2 items | [chain-helpers-files.cases.toml](chain-helpers-files.cases.toml) | 2 (2 positive) | - |
| `places`: 12 items | [places-helpers-in-a-test-block.cases.toml](places-helpers-in-a-test-block.cases.toml) | 12 (12 positive) | - |
| `places`: 6 items | [places-helpers-network-in-a-test-block.cases.toml](places-helpers-network-in-a-test-block.cases.toml) | 6 (6 positive) | - |
| `places`: 10 items | [places-helpers-in-a-lambda.cases.toml](places-helpers-in-a-lambda.cases.toml) | 10 (10 positive) | - |
| `places`: 5 items | [places-helpers-in-a-module-constant.cases.toml](places-helpers-in-a-module-constant.cases.toml) | 5 (5 positive) | - |
| `places`: 6 items | [places-helpers-in-a-spawned-task.cases.toml](places-helpers-in-a-spawned-task.cases.toml) | 6 (6 positive) | - |
| `places`: 2 items | [places-helpers-files-in-a-lambda.cases.toml](places-helpers-files-in-a-lambda.cases.toml) | 2 (2 positive) | - |
| `mix`: 10 items | [mix-helpers.cases.toml](mix-helpers.cases.toml) | 10 (10 positive) | - |
| `mix`: 6 items | [mix-helpers-network.cases.toml](mix-helpers-network.cases.toml) | 6 (6 positive) | - |
| `mix`: 2 items | [mix-helpers-files.cases.toml](mix-helpers-files.cases.toml) | 2 (2 positive) | - |
| `misuse`: 17 items | [misuse-helpers.cases.toml](misuse-helpers.cases.toml) | 17 (17 negative) | - |
| `fails`: 4 items | [fails-helpers-bad-urls.cases.toml](fails-helpers-bad-urls.cases.toml) | 4 (4 failure) | - |
| `fails`: 3 items | [fails-helpers-nobody-answers.cases.toml](fails-helpers-nobody-answers.cases.toml) | 3 (3 failure) | - |
| `fails`: `post_multipart`, `event_source`, `websocket_connect` | [fails-lines-in-other-text.cases.toml](fails-lines-in-other-text.cases.toml) | 13 (13 failure) | - |
| `stages`: 6 items | [stages-helpers-test-needs-uses.cases.toml](stages-helpers-test-needs-uses.cases.toml) | 6 (6 negative) | - |
| `std.http.compressed` | [compressed/](compressed/README.md) | 23 (23 positive) | - |
| `std.http.cookies` | [cookies/](cookies/README.md) | 16 (16 positive) | - |
| `std.http.date` | [date/](date/README.md) | 13 (13 positive) | - |
| `std.http.call` | [call/](call/README.md) | 16 (16 positive) | - |
| `std.http.basic` | [basic/](basic/README.md) | 12 (10 positive, 1 negative, 1 failure) | - |
| `std.http.bearer` | [bearer/](bearer/README.md) | 8 (7 positive, 1 negative) | - |
| `std.http.retrying` | [retrying/](retrying/README.md) | 37 (31 positive, 6 failure) | - |
| `std.http.parse_query` | [parse-query/](parse-query/README.md) | 22 (17 positive, 5 failure) | - |
| `forms`: 8 items | [forms-more-named-arguments.cases.toml](forms-more-named-arguments.cases.toml) | 8 (8 positive) | - |
| `forms`: 8 items | [forms-more-named-by-use.cases.toml](forms-more-named-by-use.cases.toml) | 8 (8 positive) | - |
| `types`: 8 items | [types-more.cases.toml](types-more.cases.toml) | 8 (8 positive) | - |
| `nest`: 8 items | [nest-more.cases.toml](nest-more.cases.toml) | 8 (8 positive) | - |
| `chain`: 8 items | [chain-more.cases.toml](chain-more.cases.toml) | 8 (8 positive) | - |
| `places`: 8 items | [places-more-in-a-test-block.cases.toml](places-more-in-a-test-block.cases.toml) | 8 (8 positive) | - |
| `places`: 8 items | [places-more-in-a-lambda.cases.toml](places-more-in-a-lambda.cases.toml) | 8 (8 positive) | - |
| `places`: 4 items | [places-more-in-a-module-constant.cases.toml](places-more-in-a-module-constant.cases.toml) | 4 (4 positive) | - |
| `mix`: 8 items | [mix-more.cases.toml](mix-more.cases.toml) | 8 (8 positive) | - |
| `misuse`: 8 items | [misuse-more.cases.toml](misuse-more.cases.toml) | 8 (8 negative) | - |
| `misuse`: 2 items | [misuse-a-credential-written-in-the-program.cases.toml](misuse-a-credential-written-in-the-program.cases.toml) | 4 (4 warning) | - |
| `mix`: `Header` | [mix-headers-that-hide-their-value.matrix.toml](mix-headers-that-hide-their-value.matrix.toml) | a matrix, every combination | - |

## Open questions

- 14.11, 7.7: a bad URL written out in the code (`http.get("http://localhost:0/")`) fails with `BadUrl` only when the program runs, as the `fails-bad-urls` tables expect; the compiler doesn't check it. Proposed: keep it so, as a URL written out and one from outside then fail the same way; a checked URL can come later as a tagged literal (10.15).
