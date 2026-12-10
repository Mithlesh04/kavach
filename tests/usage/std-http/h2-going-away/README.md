# std.http.h2.H2Client.going_away

`c.going_away() -> Bool` says whether the server said it is going away (`GOAWAY`) or the connection of the `H2Client` `c` broke: a pool replaces such a client with a new one. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md).

Each case talks to a server the same program starts on `127.0.0.1:0`: `http.serve`, which keeps the connection, or a server of its own that hangs up after the first request. A server's `GOAWAY` comes only on a stop signal, which no case sends.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-new-client-is-not-going-away](basic-a-new-client-is-not-going-away.kav) | basic | positive | `false` for a client to a live server |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it takes no arguments |
| n/a | types | | it gives a `Bool` |
| n/a | nest | | shown in the recipe, inside an `if` |
| n/a | chain | | a `Bool` ends a chain |
| n/a | places | | shown in the edges case, inside a `catch` |
| n/a | mix | | the recipe uses it with `if` and `catch` |
| [edges-true-once-the-connection-broke](edges-true-once-the-connection-broke.kav) | edges | positive | `true` after the server hung up |
| [conformance: http2-connections-take-many-requests](../../../conformance/14-standard-library/http2-connections-take-many-requests.kav) | edges | conformance | `false` after many requests |
| [conformance: a-cancelled-h2-request-never-hangs](../../../conformance/14-standard-library/a-cancelled-h2-request-never-hangs.kav) | edges | conformance | answered, or going away, after a cancelled request |
| n/a | fails | | it never fails |
| [misuse-try-where-nothing-fails](misuse-try-where-nothing-fails.kav) | misuse | warning | `try` on a `Bool`: a warning |
| [recipes-a-pool-replaces-a-broken-client](recipes-a-pool-replaces-a-broken-client.kav) | recipes | positive | keep a good client, replace a broken one |
| [recipes-retry-once-on-a-new-client](recipes-retry-once-on-a-new-client.kav) | recipes | positive | a failed request retried on a new client once the old one is going away |
| [recipes-drop-broken-clients-from-a-pool](recipes-drop-broken-clients-from-a-pool.kav) | recipes | positive | a pool keeps only the clients that aren't going away |
| n/a | stages | | no stage changes the result |
