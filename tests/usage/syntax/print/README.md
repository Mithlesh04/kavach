# print

``print(a, b, …, sep: " ", end: `\n`)`` writes its values on one line to standard output, a space between them, each shown as 1.11 says.

Spec: [1.10 Printing](../../../../docs/spec/01-basics/10-printing.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-text](basic-one-text.kav) | basic | positive | print writes a text and ends the line. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 10 rows | no values, one, several, `sep:`, an empty `sep:`, `end:`, `end:` as a template, both, in either order, a list as one value |
| n/a | layout | | made by the tool from the cases above; inside `( … )` no line break ends a statement (1.1), so arguments over several lines mean the same |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | variables, expressions, calls, several values, `sep:` and `end:` |
| [nest-in-a-lambda](nest-in-a-lambda.kav) | nest | positive | print called inside a lambda prints once for each item. |
| n/a | chain |  | print gives no value, so nothing can follow it |
| [places.cases.toml](places.cases.toml) | places | positive, 13 rows | in `main`, a function without `uses`, a method, a lambda, an `if`, `for`, `while`, a `match` arm, a `catch` handler, a `provide` block, a task, an `on threads` loop |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 5 rows | with a loop and `end:`, a `match`, templates and `sep:`, `enumerate`, an optional and `??` |
| [edges-empty-text](edges-empty-text.kav) | edges | positive | Printing empty text writes an empty line. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | Unicode, floats, decimals, optionals, escapes inside lists, tuples, chars |
| [misuse-result-used](misuse-result-used.kav) | misuse | negative | print gives no value, so its result can't be stored. |
| [misuse-separator-not-text](misuse-separator-not-text.kav) | misuse | negative | The separator `sep:` is a String, so a number there is refused. |
| [misuse-pub-function-without-console](misuse-pub-function-without-console.kav) | misuse | negative | with `default = []`, a `pub` function that prints must write `uses Console` |
| n/a | fails | | the spec gives `print` no failure while running (1.10); a value it can't show or a capability it lacks is refused while compiling |
| [recipes-receipt](recipes-receipt.kav) | recipes | positive | A receipt prints each item and its price with `sep:`, then the total. |
| n/a | stages | | `print` writes the same text in `run` and `build`; what native code leaves out is `debug` (1.10) |
| [types-a-tensor-prints-as-a-record](types-a-tensor-prints-as-a-record.kav) | types | positive | A Tensor is a record, so it prints as one: its shape and its items |
| [types-handles-print-their-type](types-handles-print-their-type.kav) | types | positive | A Shared, a Weak and a Task print as their type's name in angle brackets, never what they hold |
| [types-a-record-with-no-fields](types-a-record-with-no-fields.kav) | types | positive | A record with no fields prints as its name alone, also as another record's field |
