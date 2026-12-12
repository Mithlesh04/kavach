# debug

``debug(a, b, …, sep: " ", end: `\n`)`` takes values as `print` does and shows them with their file and line on standard error. It needs no capability and works anywhere. `kavach run` keeps it; native code (`kavach build`, `kavach run --native`) leaves it out, argument and all. Spec [1.10](../../../../docs/spec/01-basics/10-printing.md).

The spec doesn't fix the exact text of a debug line, so the cases check standard output only, never standard error.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-value-while-running](basic-a-value-while-running.kav) | basic | positive | debug leaves standard output as it is |
| [forms-several-values-with-sep-and-end](forms-several-values-with-sep-and-end.kav) | forms | positive | several values, `sep:` and `end:` |
| [forms-file-and-line-on-standard-error](forms-file-and-line-on-standard-error.kav) | forms | positive | A debug line on standard error is the file's name, a colon, the line, a colon and a space, then the values |
| [forms-file-name-in-a-project](forms-file-name-in-a-project.kav) | forms | positive | in another module of a project: `shop.kav:12: 42` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 13 rows | a literal, text, a const, a let, an expression, a call, a template, several values, `sep:` and `end:`, a record, a list, `none`, no values |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml, alone, in a list, in a tuple, after text |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda's block, once per item |
| [conformance: debug-needs-no-capability](../../../conformance/08-capabilities/debug-needs-no-capability.kav) | places | conformance | in a `pub` function without `uses` |
| [mix-in-a-match-arm](mix-in-a-match-arm.kav) | mix | positive | in the block of one `match` arm |
| [edges-argument-left-out-in-native-code](edges-argument-left-out-in-native-code.kav) | edges | positive | native code never works out the argument |
| [edges-argument-worked-out-by-kavach-run](edges-argument-worked-out-by-kavach-run.kav) | edges | positive | `kavach run` works out the argument |
| [fails-argument-panics-under-kavach-run](fails-argument-panics-under-kavach-run.kav) | fails | failure | `kavach run` works out an argument that panics; native code leaves it out ([edges](edges-argument-left-out-in-native-code.kav)) |
| [misuse-separator-not-text](misuse-separator-not-text.kav) | misuse | negative | a number as `sep:` |
| [conformance: secret-cannot-be-debugged](../../../conformance/02-types/secret-cannot-be-debugged.kav) | misuse | conformance | a secret field given to debug |
| [recipes-trace-a-discount](recipes-trace-a-discount.kav) | recipes | positive | debug lines along a price calculation |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | the stage difference, kept by `kavach run` and left out by native code, is the two `edges` cases above |
| n/a | nest, chain | | `debug` gives no value, as `print` gives none (1.10, 3.7), so it can't stand inside an expression or start a chain; calls inside its arguments are the `inputs` rows |
