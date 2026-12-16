# std.http.EventSource.last_id

`source.last_id() -> String` gives the last event id the server sent on an `EventSource`, the one sent back as `last-event-id` on reconnecting. A program saves it to go on later from where it was, with `http.event_source(url, last_event_id:)` ([spec 14.11.10](../../../../docs/spec/14-standard-library/11-http/10-event-source.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-after-an-event](basic-after-an-event.kav) | basic | positive | The id of the event just read |
| [types-helpers-network.cases.toml](../types-helpers-network.cases.toml), row `EventSource.last_id` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers-network.cases.toml](../nest-helpers-network.cases.toml), row `EventSource.last_id` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers-network.cases.toml](../chain-helpers-network.cases.toml), row `EventSource.last_id` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-network-in-a-test-block.cases.toml](../places-helpers-network-in-a-test-block.cases.toml), row `EventSource.last_id` | places | positive, 1 row | in a `test` block with `uses Net`, against a server of the same test |
| [places-helpers-in-a-spawned-task.cases.toml](../places-helpers-in-a-spawned-task.cases.toml), row `EventSource.last_id` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [mix-helpers-network.cases.toml](../mix-helpers-network.cases.toml), row `ids-kept-in-a-shared-value` | mix | positive, 1 row | with loops, `match`, tasks and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | A later event without an id, a later id, an id holding a NUL, three-byte characters |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `EventSource.last_id` | misuse | negative, 1 row | refused when compiling |
| [recipes-go-on-after-a-restart](recipes-go-on-after-a-restart.kav) | recipes | positive | The id saved, then given as `last_event_id` |
| n/a | inputs | | it takes nothing |
| n/a | forms | | a method with no argument: one way to write it |
| n/a | fails | | it reads a text the source keeps: it can't fail |
| n/a | stages | | it is a method of an `EventSource`, and making one needs `Net` already: the row of `event_source` in [stages-helpers-test-needs-uses.cases.toml](../stages-helpers-test-needs-uses.cases.toml) |
| n/a | layout | | made by the tool from the other cases |
