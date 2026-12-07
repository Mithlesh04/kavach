# std.io.read_line

`io.read_line() -> String?` gives the next line typed, without its line ending, or `none` at the end of input. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case reads the text of its `Stdin:` header; a case without one meets the end of input at once.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-lines-until-the-end](basic-count-lines-until-the-end.kav) | basic | positive | read until `none` |
| [conformance: io-input-ends-with-none](../../../conformance/14-standard-library/io-input-ends-with-none.kav) | basic | positive | `none` at the end of input |
| n/a | forms | | not required for a function |
| n/a | inputs | | it takes no arguments |
| [nest-default-name](nest-default-name.kav) | nest | positive | inside a template, with `??` |
| [chain-trim-and-measure](chain-trim-and-measure.kav) | chain | positive | trim and len |
| [edges-the-end-stays-the-end](edges-the-end-stays-the-end.kav) | edges | positive | every read after the end is `none` |
| [edges-an-empty-line-is-not-the-end](edges-an-empty-line-is-not-the-end.kav) | edges | positive | an empty line is `""`, not `none` |
| [misuse-optional-as-text](misuse-optional-as-text.kav) | misuse | negative | `String?` kept as `String` |
| [misuse-a-question-argument](misuse-a-question-argument.kav) | misuse | negative | a question passed to it |
| [conformance: io-needs-console](../../../conformance/14-standard-library/io-needs-console/src/main.kav) | misuse | negative | without default capabilities, a function must list `Console` |
| [recipes-add-up-typed-prices](recipes-add-up-typed-prices.kav) | recipes | positive | prices read one per line, then totalled |
| [stages-none-under-test](stages-none-under-test.kav) | stages | positive | kavach run reads the line given on standard input; under kavach test io.read_line gives none at once, so a test never waits for typing. |
