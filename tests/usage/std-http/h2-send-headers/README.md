# std.http.h2.send_headers

`h2.send_headers(link, stream, headers) -> Link ! H2Error` sends a response's headers (`:status` first) on `stream` and leaves the stream open: `h2.send_data` sends the body after them, and `h2.send_trailers` may end it. It gives the `Link` to use next. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md).

Each case runs its own HTTP/2 server without TLS on `127.0.0.1:0` (`h2.accept`, `h2.next`) and asks it with `h2.request`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-headers-then-the-body](basic-headers-then-the-body.kav) | basic | positive | headers, then the body with `send_data` |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the headers are a list of `Header`, as for `h2.respond`, shown in [h2-respond](../h2-respond/README.md) |
| n/a | types | | it takes and gives a `Link`; a dict for the headers is a misuse case |
| n/a | nest | | it gives the next `Link`, which every case keeps |
| n/a | chain | | the `Link` it gives goes to `send_data`, in every case |
| n/a | places | | the same as `h2.respond`, in a server loop |
| n/a | mix | | the recipe uses it with a `for` loop of `send_data` |
| [edges-a-204-ends-with-no-data](edges-a-204-ends-with-no-data.kav) | edges | positive | a 204 ended by one empty `send_data` |
| n/a | fails | | the spec doesn't say what it does on a stream already ended or after the client left |
| [misuse-headers-as-a-dict](misuse-headers-as-a-dict.kav) | misuse | negative | a dict for the headers |
| [recipes-a-csv-export](recipes-a-csv-export.kav) | recipes | positive | `content-type` first, then rows as they are made |
| [recipes-not-modified-when-the-tag-matches](recipes-not-modified-when-the-tag-matches.kav) | recipes | positive | 304 with no body when `if-none-match` matches, 200 otherwise |
| [recipes-json-or-csv-by-accept](recipes-json-or-csv-by-accept.kav) | recipes | positive | the content type chosen by the `accept` header |
| n/a | stages | | no stage changes the result |
