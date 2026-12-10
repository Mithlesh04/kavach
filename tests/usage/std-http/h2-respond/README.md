# std.http.h2.respond

`h2.respond(link, stream, headers, body) -> Link ! H2Error` sends a whole response on `stream`: its headers (`:status` first), then its body, ending the stream. A server that speaks HTTP/2 itself reads each request with `h2.next` and answers it with `respond`; it gives the `Link` to use next. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md).

Each case runs its own HTTP/2 server without TLS on `127.0.0.1:0` (`h2.accept`, `h2.next`) and asks it with `h2.request` or an `H2Client`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-answer-one-request](basic-answer-one-request.kav) | basic | positive | one request read and answered |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-a-body-from-the-request](inputs-a-body-from-the-request.kav) | inputs | positive | a body worked out from the request's path and body |
| n/a | types | | it takes a list of `Header` and `Bytes`; a dict is a misuse case |
| n/a | nest | | it gives the next `Link`, which every case keeps |
| n/a | chain | | each `Link` it gives goes to the next `h2.next`, in every case |
| n/a | places | | a server loop is the place it is used, in every case |
| n/a | mix | | the recipe uses it with `match` and a record |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | a 404 with no body, a `content-type`, a body past the first window |
| [conformance: http2-requests-are-open-at-once](../../../conformance/14-standard-library/http2-requests-are-open-at-once.kav) | edges | conformance | answers sent in another order than the requests came |
| n/a | fails | | the spec doesn't say what it does after the client left |
| [misuse-headers-as-a-dict](misuse-headers-as-a-dict.kav) | misuse | negative | a dict for the headers |
| [recipes-route-by-path](recipes-route-by-path.kav) | recipes | positive | answers by path on one connection, 404 for the rest |
| [recipes-look-up-an-order-by-id](recipes-look-up-an-order-by-id.kav) | recipes | positive | an order looked up by the id in the path: 200, 404 or 400 |
| [recipes-refuse-a-body-past-a-limit](recipes-refuse-a-body-past-a-limit.kav) | recipes | positive | 413 for a body past 20 bytes, a word count otherwise |
| n/a | stages | | no stage changes the result |
