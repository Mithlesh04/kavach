# std.http.event_source

`http.event_source(url, headers: [Header] = [], last_event_id: String = "", roots: String = "") -> EventSource ! HttpError` connects to a stream of server-sent events, as a browser's `EventSource` does. `source.next()` gives the next `ServerEvent(event:, data:, id:)`, connecting again when the connection ends, and `none` once the server answers 204. It needs `Net`, and `next` `Clock` too ([spec 14.11.10](../../../../docs/spec/14-standard-library/11-http/10-event-source.md)). The servers here send `retry: 10`, so a case never waits the 3 seconds a client waits by default.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-events](basic-two-events.kav) | basic | positive | Two events from a server in the same program |
| [forms-helpers-network-named-arguments.cases.toml](../forms-helpers-network-named-arguments.cases.toml), row `event_source` | forms | positive, 1 row | every argument by name; `post_form` and `post_multipart` are `Known-bug`: the code names `url` `target` |
| [forms-helpers-network-named-by-use.cases.toml](../forms-helpers-network-named-by-use.cases.toml), row `event_source` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | What the server sees: `accept`, a header given, `last-event-id` given and left out |
| [types-helpers-network.cases.toml](../types-helpers-network.cases.toml), row `event_source` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers-network.cases.toml](../nest-helpers-network.cases.toml), row `event_source` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers-network.cases.toml](../chain-helpers-network.cases.toml), row `event_source` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-network-in-a-test-block.cases.toml](../places-helpers-network-in-a-test-block.cases.toml), row `event_source` | places | positive, 1 row | in a `test` block with `uses Net`, against a server of the same test |
| [places-helpers-in-a-spawned-task.cases.toml](../places-helpers-in-a-spawned-task.cases.toml), row `event_source` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [mix-helpers-network.cases.toml](../mix-helpers-network.cases.toml), row `events-matched-by-name` | mix | positive, 1 row | with loops, `match`, tasks and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | Several data lines, a comment, an unknown field, an event with no data, empty data, CR LF, an event cut off |
| [edges-no-more-events](edges-no-more-events.kav) | edges | positive | `none` again and again after a 204 |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `event_source` | misuse | negative, 1 row | refused when compiling |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 4 rows | A status but 200: `Status`; another content type: `BadMessage` |
| [fails-helpers-bad-urls.cases.toml](../fails-helpers-bad-urls.cases.toml), row `event_source` | fails | failure, 1 row | a user and password, port 0, another scheme: `BadUrl` |
| [fails-helpers-nobody-answers.cases.toml](../fails-helpers-nobody-answers.cases.toml), row `event_source` | fails | failure, 1 row | a server that has stopped: `Network` |
| [fails-lines-in-other-text.cases.toml](../fails-lines-in-other-text.cases.toml), rows `last-event-id-…` | fails | failure, 3 rows | a CR, LF or NUL in `last_event_id`: `BadMessage`, with nothing sent |
| [recipes-follow-a-build-to-its-end](recipes-follow-a-build-to-its-end.kav) | recipes | positive | Steps shown until an event named `end` |
| [stages-helpers-test-needs-uses.cases.toml](../stages-helpers-test-needs-uses.cases.toml), row `event_source` | stages | negative, 1 row | `main` has every capability; a `test` block without `uses` is refused at check |
| [conformance: http-event-source-reconnects-with-the-last-id](../../../conformance/14-standard-library/http-event-source-reconnects-with-the-last-id.kav) | edges | conformance | connecting again with `last-event-id` |
| not written | edges | | An event past `max_body_bytes`: a case would send more than 10 MB |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
