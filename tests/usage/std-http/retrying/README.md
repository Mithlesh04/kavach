# std.http.retrying

`http.retrying(method, call, retry: Retry = Retry()) -> Response ! HttpError` gives `call()`'s response, `call` run again while it fails with a `Network` error (but `Denied`) or answers with a status in `retry.statuses`, until `retry.attempts` tries are made. A method that isn't idempotent is tried once, unless `any_method` is `true`. It needs `Clock`, for the waits ([spec 14.11.11](../../../../docs/spec/14-standard-library/11-http/11-around-a-request.md)). No case waits: programs set `wait: 0.ms`, and the waits themselves are checked in `test` blocks with `time.freeze` (14.4), where a sleep moves the clock on at once.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-busy-twice-then-ready](basic-busy-twice-then-ready.kav) | basic | positive | 503 twice, then 200 |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `retrying` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `retrying` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | Each field of a `Retry` that says how often and for what: `attempts`, `statuses`, `any_method` |
| [types-more.cases.toml](../types-more.cases.toml), row `retrying` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `retrying` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `retrying` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `retrying` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `retrying` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-more.cases.toml](../mix-more.cases.toml), row `two-services-in-tasks` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 14 rows | Three tries used up, each status tried again, statuses that aren't, each idempotent method and two that aren't |
| [edges-how-long-it-waits.cases.toml](edges-how-long-it-waits.cases.toml) | edges | positive, 7 rows | On a frozen clock: the doubling, `most_wait`, `retry-after` in seconds and as a date, one that asks too much |
| [edges-an-error-then-an-answer](edges-an-error-then-an-answer.kav) | edges | positive | A `Network` error, then 200 |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `retrying` | misuse | negative, 1 row | refused when compiling |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | `Refused`, `TimedOut` and `Failed` after three tries, `Denied` after one; a `POST` after one |
| [fails-a-bad-url-is-not-tried-again](fails-a-bad-url-is-not-tried-again.kav) | fails | failure | `BadUrl` after one try |
| [recipes-send-an-order-once](recipes-send-an-order-once.kav) | recipes | positive | A `POST` tried again with the same order number |
| n/a | stages | | it needs `Clock`, which a `test` block always has (11.8), and no `require`: it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
