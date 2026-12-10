# std.io.colors

`io.colors() -> Bool` says whether standard output shows colors: it is a terminal, and `NO_COLOR` is not set. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case's output is captured, so it never shows colors here.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: io-colors-need-a-terminal](../../../conformance/14-standard-library/io-colors-need-a-terminal.kav) | basic | positive | `false` when not a terminal |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | takes nothing and gives a `Bool`; it has no type parameter |
| [nest-colors-and-terminal](nest-colors-and-terminal.kav) | nest | positive | inside an `if` and an `or` |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | inside a helper function main calls: row `colors` |
| [mix-with-match.cases.toml](../mix-with-match.cases.toml) | mix | positive, 1 row | matched against a pattern, with a default arm: row `colors` |
| [mix-control-flow.cases.toml](../mix-control-flow.cases.toml) | mix | positive, 2 rows | in a lambda `filter` calls, and with `not`, `and` and `or`: rows `colors-…` |
| [edges-no-color-set](edges-no-color-set.kav) | edges | positive | `false` with `NO_COLOR` set |
| [misuse-a-color-argument](misuse-a-color-argument.kav) | misuse | negative | an argument passed to it |
| n/a | fails | | it gives a `Bool` for any output; 14.6 gives it no error and no panic |
| [recipes-mark-a-failure](recipes-mark-a-failure.kav) | recipes | positive | red `FAIL` only where colors show |
| [recipes-service-status](recipes-service-status.kav) | recipes | positive | up and down painted through one helper only where colors show |
| [recipes-bar-chart-legend](recipes-bar-chart-legend.kav) | recipes | positive | a chart's legend says when colors are off |
| [stages-off-under-test](stages-off-under-test.kav) | stages | positive | Under kavach test the output is not a terminal, so io.colors is false there, whatever NO_COLOR says. |
