# std.http.events

`http.events(r, feed: fn(EventStream) ! NetError) -> Response` answers with server-sent events: `200` with `text/event-stream`, then `feed` runs on the connection's own task. `out.send(data, event: "", id: "")` sends one event; each line of `data` is a `data:` line ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/06-websockets.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-events](basic-two-events.kav) | basic | positive | Two named events |
| [misuse-feed-of-the-wrong-type](misuse-feed-of-the-wrong-type.kav) | misuse | negative | Text where the feed function goes |
| [recipes-report-progress](recipes-report-progress.kav) | recipes | positive | A job's progress sent as one event per step |
| [recipes-a-build-log-line-by-line](recipes-a-build-log-line-by-line.kav) | recipes | positive | A two-line log sent as two `data:` lines, with ids |
| [recipes-low-stock-alerts-as-json](recipes-low-stock-alerts-as-json.kav) | recipes | positive | JSON alerts as events, decoded by the client |
| [recipes-only-the-feeds-it-knows](recipes-only-the-feeds-it-knows.kav) | recipes | positive | A feed's name from the URL, matched against the feeds there are |
| [edges-line-breaks-in-data.cases.toml](edges-line-breaks-in-data.cases.toml) | edges | positive, 6 rows | A CR, a CR LF and an LF in `data` each end a line |
| [edges-a-name-from-the-request](edges-a-name-from-the-request.kav) | edges | positive | A line break in a name from outside: the event is never sent |
| [misuse-a-line-break-in-the-name-or-id.cases.toml](misuse-a-line-break-in-the-name-or-id.cases.toml) | misuse | negative, 5 rows | An LF or a CR in a known `event` or `id` |
| [conformance: http-websockets-and-events](../../../conformance/14-standard-library/http-websockets-and-events.kav) | edges | positive | Covered by conformance: data of two lines |
| [conformance: http2-websockets-and-events-get-501](../../../conformance/14-standard-library/http2-websockets-and-events-get-501.kav) | fails | failure | Covered by conformance: 501 over HTTP/2 |
| n/a | nest, chain | | The `Response` it gives is only returned from a handler |
| not written | edges | | The `id:` line's form, an event sent without a name, and an empty `data` are not given by the spec |
| n/a | stages | | it works on a connection or request already open, which only code with `Net` has; the stage rules are those of the call that opened it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [places-in-a-handler-match-arm.cases.toml](../places-in-a-handler-match-arm.cases.toml), row `events` | places | positive, 1 row | in a `match` arm of a handler |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 3 rows | every argument by name, named by `use`, a named feed function |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | data from a variable, a template, each item of a list, a call; the event name from a variable |
| [types-the-feed-function-type](types-the-feed-function-type.kav) | types | positive | the feed kept in a constant of type `fn(EventStream) ! NetError` |
| [mix-an-event-per-order-by-match](mix-an-event-per-order-by-match.kav) | mix | positive | a `for` loop over orders, each event named by a `match` |
