# std.http.date

`http.date(ms) -> String` writes the moment `ms`, milliseconds since 1970 (14.4), as an HTTP date, always in GMT: `Wed, 04 Nov 2026 09:05:30 GMT`. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)). `http.retry_after` reads such a date back.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-moment-as-a-header-writes-it](basic-a-moment-as-a-header-writes-it.kav) | basic | positive | The spec's own moment |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `date` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `date` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | A literal, a variable, a sum, a moment `time.parse_moment` read |
| [types-more.cases.toml](../types-more.cases.toml), row `date` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `date` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `date` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `date` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `date` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-more-in-a-module-constant.cases.toml](../places-more-in-a-module-constant.cases.toml), row `date` | places | positive, 1 row | working out a module constant before `main` |
| [mix-more.cases.toml](../mix-more.cases.toml), row `a-record-with-its-expiry` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | The moment 0 and one before it, a part of a second, leap days, the end of a year, a day of one digit |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `date` | misuse | negative, 1 row | refused when compiling |
| [recipes-an-offer-that-says-when-it-changed](recipes-an-offer-that-says-when-it-changed.kav) | recipes | positive | `last-modified` from a moment, and 304 for a client that holds it |
| n/a | fails | | no failure is named by the spec; how far a moment may be from 1970 is left open |
| n/a | stages | | no capability, and the spec names no `require`: it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
