# std.io.write

`io.write(text)` prints `text` without a line end, shown at once: for a prompt, or a line drawn again with `\r`. It gives nothing. It needs `Console`. See [spec 14.6](../../../../docs/spec/14-standard-library/06-io-and-cli.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-label-before-a-value](basic-a-label-before-a-value.kav) | basic | positive | a label, then a print on the same line |
| n/a | forms | | not required for a function |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | literal, variable, joined text, a method's result, a joined list |
| n/a | nest | | it gives no value to use inside an expression |
| n/a | chain | | it gives no value to chain |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | empty text, Devanagari, an emoji |
| [edges-several-writes-one-line](edges-several-writes-one-line.kav) | edges | positive | many writes make one line |
| [misuse-a-number](misuse-a-number.kav) | misuse | negative | a number where text goes |
| [misuse-its-result-kept](misuse-its-result-kept.kav) | misuse | negative | its result kept in a name |
| [recipes-ask-for-a-name](recipes-ask-for-a-name.kav) | recipes | positive | a prompt, the answer read, a greeting on the same line |
| n/a | stages | | `io.write` prints the same at every stage; under `kavach test` its output is captured (11.8) and `Console` is always there, so nothing changes |
