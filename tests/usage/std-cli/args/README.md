# std.cli.args

`cli.args() -> [String]` gives the program's arguments, without its own name. It needs `Env`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case gives its arguments with the `// args:` header, separated by spaces, so an empty argument or one with a space can't be written.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: cli-args-are-the-arguments-without-the-name](../../../conformance/14-standard-library/cli-args-are-the-arguments-without-the-name.kav) | basic | positive | the arguments, in order |
| n/a | forms | | not required for a function |
| n/a | inputs | | it takes no arguments |
| [nest-count-the-arguments](nest-count-the-arguments.kav) | nest | positive | inside a template |
| [chain-upper-and-join](chain-upper-and-join.kav) | chain | positive | map and join |
| [edges-no-arguments](edges-no-arguments.kav) | edges | positive | an empty list |
| [edges-unicode-argument](edges-unicode-argument.kav) | edges | positive | arguments past ASCII |
| [fails-first-of-no-arguments](fails-first-of-no-arguments.kav) | fails | failure | index 0 of no arguments panics |
| [misuse-list-as-text](misuse-list-as-text.kav) | misuse | negative | the list kept as one `String` |
| [conformance: cli-args-need-env](../../../conformance/14-standard-library/cli-args-need-env.kav) | misuse | negative | a `pub fn` without `uses Env` |
| [recipes-total-the-prices-given](recipes-total-the-prices-given.kav) | recipes | positive | prices given as arguments, totalled |
| [stages-test-needs-env.cases.toml](../stages-test-needs-env.cases.toml), row `std.cli.args` | stages | negative | `main` has every capability; a `test` block without `uses Env` is refused at check |
| [stages-fake-env-gives-no-arguments](stages-fake-env-gives-no-arguments.kav) | stages | positive | under `with Env = fake`, `cli.args()` is `[]` |
