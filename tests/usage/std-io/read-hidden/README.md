# std.io.read_hidden

`io.read_hidden() -> String?` reads a line typed without showing it, for a password, when standard input is a terminal; otherwise an ordinary line, so a pipe can answer it. It gives `none` at the end of input, and at once under `kavach test`. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case's standard input is a pipe holding the text of its `Stdin:` header, so `read_hidden` reads it as an ordinary line; a case without one meets the end of input at once.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ask-for-a-password](basic-ask-for-a-password.kav) | basic | positive | a password, empty at the end of input |
| [conformance: io-input-ends-with-none](../../../conformance/14-standard-library/io-input-ends-with-none.kav) | basic | positive | `none` at the end of input |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | takes nothing and gives `String?`; it has no type parameter |
| [nest-compare-with-none](nest-compare-with-none.kav) | nest | positive | inside a comparison |
| [chain-trim-and-measure](chain-trim-and-measure.kav) | chain | positive | trim and len |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | inside a helper function main calls: row `read_hidden` |
| [mix-with-match.cases.toml](../mix-with-match.cases.toml) | mix | positive, 1 row | matched against a pattern, with a default arm: row `read_hidden` |
| [mix-control-flow.cases.toml](../mix-control-flow.cases.toml) | mix | positive, 2 rows | in a `while` loop left with `break`, and a `match` with a guard: rows `read_hidden-…` |
| [edges-the-end-stays-the-end](edges-the-end-stays-the-end.kav) | edges | positive | `none` again, mixed with `read_line` |
| [edges-a-pipe-answers-it](edges-a-pipe-answers-it.kav) | edges | positive | a pipe answers it with an ordinary line |
| [misuse-optional-as-text](misuse-optional-as-text.kav) | misuse | negative | `String?` kept as `String` |
| n/a | fails | | the end of input is `none`, not a failure; 14.6 gives it no error and no panic |
| [recipes-confirm-a-new-password](recipes-confirm-a-new-password.kav) | recipes | positive | a new password asked twice, compared |
| [recipes-log-in-with-a-pin](recipes-log-in-with-a-pin.kav) | recipes | positive | a name read plainly, a PIN hidden, checked against a dict |
| [recipes-ask-until-the-password-is-strong](recipes-ask-until-the-password-is-strong.kav) | recipes | positive | a hidden password asked again until it is strong enough |
| [stages-none-under-test](stages-none-under-test.kav) | stages | positive | `run` reads the piped line; under `kavach test` it gives `none` at once (14.6) |
