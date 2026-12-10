# std.cli.args

`cli.args() -> [String]` gives the program's arguments, without its own name. It needs `Env`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

A case gives its arguments with the `// args:` header, separated by spaces, so an empty argument or one with a space can't be written.

| Case | Category | Check | About |
|---|---|---|---|
| [conformance: cli-args-are-the-arguments-without-the-name](../../../conformance/14-standard-library/cli-args-are-the-arguments-without-the-name.kav) | basic | positive | the arguments, in order |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | it takes no arguments |
| n/a | types | | takes no value and gives `[String]`; it has no type parameter |
| [nest-count-the-arguments](nest-count-the-arguments.kav) | nest | positive | inside a template |
| [chain-upper-and-join](chain-upper-and-join.kav) | chain | positive | map and join |
| [places-in-a-helper.cases.toml](../places-in-a-helper.cases.toml) | places | positive, 1 row | inside a helper function main calls: row `args` |
| [mix-count-in-a-dict](mix-count-in-a-dict.kav) | mix | positive | each argument counted in a dict, in a `for` loop |
| [edges-no-arguments](edges-no-arguments.kav) | edges | positive | an empty list |
| [edges-unicode-argument](edges-unicode-argument.kav) | edges | positive | arguments past ASCII |
| [misuse-list-as-text](misuse-list-as-text.kav) | misuse | negative | the list kept as one `String` |
| [conformance: cli-args-need-env](../../../conformance/14-standard-library/cli-args-need-env.kav) | misuse | negative | a `pub fn` without `uses Env` |
| [fails-first-of-no-arguments](fails-first-of-no-arguments.kav) | fails | failure | index 0 of no arguments panics |
| [recipes-total-the-prices-given](recipes-total-the-prices-given.kav) | recipes | positive | prices given as arguments, totalled |
| [recipes-count-each-word](recipes-count-each-word.kav) | recipes | positive | each word given counted, the most frequent first |
| [recipes-flags-and-names](recipes-flags-and-names.kav) | recipes | positive | flags told from names, each name greeted |
| [stages-test-needs-env.cases.toml](../stages-test-needs-env.cases.toml), row `std.cli.args` | stages | negative | `main` has every capability; a `test` block without `uses Env` is refused at check |
| [stages-fake-env-gives-no-arguments](stages-fake-env-gives-no-arguments.kav) | stages | positive | under `with Env = fake`, `cli.args()` is `[]` |
