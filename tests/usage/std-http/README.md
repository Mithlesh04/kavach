# std-http

Usage cases for `std.http`, HTTP clients and servers, and its submodules `std.http.h2`, `std.http.h3` and `std.http.hpack` ([spec 14.11](../../../docs/spec/14-standard-library/11-http/README.md)). Format: [format.md](../format.md).

Every case that uses the network has `Needs: net` and talks only to a server the same program starts on `127.0.0.1:0`; none prints an address or a port. A URL the client refuses fails before anything is sent, so those cases need no network. Cases that write a file do it inside a folder they make and remove. HTTP/3 and TLS servers need a certificate the spec gives none of, so their positive cases are not written. Of the submodules, only the parts whose results the spec or an RFC fixes without a certificate are covered: HPACK blocks, QPACK blocks, and `h2.request` to the program's own server without TLS.

`layout` cases come from the tool. `types`, `places` and `mix` are not written yet for any item.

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
| `std.http.h3.encode` | [h3-encode/](h3-encode/README.md) | 2 (1 positive, 1 negative) | edges, recipes: the spec doesn't fix a QPACK block's bytes |
| `std.http.h3.decode` | [h3-decode/](h3-decode/README.md) | 2 (1 positive, 1 negative) | recipes; inputs and fails only in conformance |
| `std.http.hpack.encode` | [hpack-encode/](hpack-encode/README.md) | 9 (8 positive, 1 negative) | - |
| `std.http.hpack.decode` | [hpack-decode/](hpack-decode/README.md) | 3 (2 positive, 1 negative) | edges and fails only in conformance |
| `std.http.hpack.huffman` | [hpack-huffman/](hpack-huffman/README.md) | 3 (2 positive, 1 negative) | recipes; fails only in conformance |
| `stages`: 8 items | [stages-test-needs-uses.cases.toml](stages-test-needs-uses.cases.toml) | 8 (8 negative) | - |
| `stages`: `get`, `post`, `request` | [stages-fake-network.cases.toml](stages-fake-network.cases.toml) | 3 (3 positive) | - |

## Open questions

- 14.11, 7.7: a bad URL written out in the code (`http.get("http://localhost:0/")`) fails with `BadUrl` only when the program runs, as the `fails-bad-urls` tables expect; the compiler doesn't check it. Proposed: keep it so, as a URL written out and one from outside then fail the same way; a checked URL can come later as a tagged literal (10.15).
