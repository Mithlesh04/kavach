# std.http.h2.send_trailers

`h2.send_trailers(link, stream, trailers) -> Link ! H2Error` sends header fields after a response's body and ends the stream, as gRPC sends its `grpc-status`. It gives the `Link` to use next. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md).

Each case runs its own HTTP/2 server without TLS on `127.0.0.1:0` and asks it with `h2.request`. The cases check that the trailers end the stream, so the answer comes whole. What the client sees of the trailers is left out: the spec doesn't say whether `h2.request`'s `H2Message` holds them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-trailers-end-the-stream](basic-trailers-end-the-stream.kav) | basic | positive | headers, an open body, then trailers |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | the trailers are a list of `Header`, as `send_headers` takes them |
| n/a | types | | a dict for the trailers is a misuse case |
| n/a | nest | | it gives the next `Link`, which every case keeps |
| n/a | chain | | the recipes pass each `Link` it gives to the next call |
| n/a | places | | the same as `h2.respond`, in a server loop |
| n/a | mix | | the recipes use it in a helper with the other `h2` calls |
| n/a | edges | | trailers with no body before them, or none at all: the spec doesn't say |
| n/a | fails | | the spec doesn't say what it does on a stream already ended |
| [misuse-trailers-as-a-dict](misuse-trailers-as-a-dict.kav) | misuse | negative | a dict for the trailers |
| [recipes-a-grpc-style-answer](recipes-a-grpc-style-answer.kav) | recipes | positive | `send_headers`, `send_data` and `send_trailers` in one helper, each `Link` to the next |
| [recipes-a-row-count-after-an-export](recipes-a-row-count-after-an-export.kav) | recipes | positive | a row count sent as a trailer after a CSV export |
| [recipes-a-grpc-status-per-method](recipes-a-grpc-status-per-method.kav) | recipes | positive | `grpc-status` 0 or 12 in the trailers, by the method's path |
| n/a | stages | | no stage changes the result |
