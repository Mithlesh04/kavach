# std.io.colors

`io.colors() -> Bool` says whether standard output shows colors: it is a terminal, and `NO_COLOR` is not set. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case's output is captured, so it never shows colors here.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: io-colors-need-a-terminal](../../../conformance/14-standard-library/io-colors-need-a-terminal.kav) | basic | positive | `false` when not a terminal |
| n/a | forms | | not required for a function |
| n/a | inputs | | it takes no arguments |
| [nest-colors-and-terminal](nest-colors-and-terminal.kav) | nest | positive | inside an `if` and an `or` |
| n/a | chain | | it gives a `Bool`, which has no method to chain |
| [edges-no-color-set](edges-no-color-set.kav) | edges | positive | `false` with `NO_COLOR` set |
| [misuse-a-color-argument](misuse-a-color-argument.kav) | misuse | negative | an argument passed to it |
| [recipes-mark-a-failure](recipes-mark-a-failure.kav) | recipes | positive | red `FAIL` only where colors show |
| [stages-off-under-test](stages-off-under-test.kav) | stages | positive | Under kavach test the output is not a terminal, so io.colors is false there, whatever NO_COLOR says. |
