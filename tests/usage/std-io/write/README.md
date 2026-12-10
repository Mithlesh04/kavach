# std.io.write

`io.write(text)` prints `text` without a line end, shown at once: for a prompt, or a line drawn again with `\r`. It gives nothing. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-label-before-a-value](basic-a-label-before-a-value.kav) | basic | positive | a label, then a print on the same line |
| n/a | forms | | not required for a function |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, variable, joined text, a method's result, a joined list |
| n/a | types | | takes one `String` and gives nothing; it has no type parameter |
| n/a | nest | | it gives no value to use inside an expression |
| n/a | chain | | it gives no value to chain |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda `for_each` runs |
| [mix-with-match](mix-with-match.kav) | mix | positive | a `match` picks the text it prints |
| [mix-control-flow.cases.toml](../mix-control-flow.cases.toml) | mix | positive, 4 rows | in a `for` loop over `enumerate`, a `while` loop, a `for` loop over a dict, and with `??`: rows `write-…` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | empty text, mixed scripts, an emoji |
| [edges-several-writes-one-line](edges-several-writes-one-line.kav) | edges | positive | many writes make one line |
| [misuse-a-number](misuse-a-number.kav) | misuse | negative | a number where text goes |
| [misuse-its-result-kept](misuse-its-result-kept.kav) | misuse | negative | its result kept in a name |
| n/a | fails | | 14.6 gives it no error and no panic |
| [recipes-ask-for-a-name](recipes-ask-for-a-name.kav) | recipes | positive | a prompt, the answer read, a greeting on the same line |
| [recipes-dots-while-checking](recipes-dots-while-checking.kav) | recipes | positive | a dot per step on one line, then a summary |
| [recipes-receipt-on-one-line](recipes-receipt-on-one-line.kav) | recipes | positive | items written with commas between, the total at the end |
| n/a | stages | | `io.write` prints the same at every stage; under `kavach test` its output is captured (11.8) and `Console` is always there, so nothing changes |
