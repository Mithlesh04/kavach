# std.http.events

`http.events(r, feed: fn(EventStream) ! NetError) -> Response` answers with server-sent events: `200` with `text/event-stream`, then `feed` runs on the connection's own task. `out.send(data, event: "", id: "")` sends one event; each line of `data` is a `data:` line ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/06-websockets.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-events](basic-two-events.kav) | basic | positive | Two named events |
| [misuse-feed-of-the-wrong-type](misuse-feed-of-the-wrong-type.kav) | misuse | negative | Text where the feed function goes |
| [recipes-report-progress](recipes-report-progress.kav) | recipes | positive | A job's progress sent as one event per step |
| [conformance: http-websockets-and-events](../../../conformance/14-standard-library/http-websockets-and-events.kav) | edges | positive | Covered by conformance: data of two lines |
| [conformance: http2-websockets-and-events-get-501](../../../conformance/14-standard-library/http2-websockets-and-events-get-501.kav) | fails | failure | Covered by conformance: 501 over HTTP/2 |
| n/a | nest, chain | | The `Response` it gives is only returned from a handler |
| not written | inputs | | The `id:` line's form, an event sent without a name, and an empty `data` are not given by the spec |
| n/a | stages | | it works on a connection or request already open, which only code with `Net` has; the stage rules are those of the call that opened it |
