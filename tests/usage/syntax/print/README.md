# print

``print(a, b, …, sep: " ", end: `\n`)`` writes its values on one line to standard output, a space between them, each shown as 1.11 says.

Spec: [1.10 Printing](../../../../docs/spec/01-basics/10-printing.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-text](basic-one-text.kav) | basic | positive | print writes a text and ends the line. |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 7 rows | variables, expressions, calls, several values, `sep:` and `end:` |
| [nest-in-a-lambda](nest-in-a-lambda.kav) | nest | positive | print called inside a lambda prints once for each item. |
| n/a | chain |  | print gives no value, so nothing can follow it |
| [edges-empty-text](edges-empty-text.kav) | edges | positive | Printing empty text writes an empty line. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | Unicode, floats, decimals, optionals, escapes inside lists, tuples, chars |
| [misuse-result-used](misuse-result-used.kav) | misuse | negative | print gives no value, so its result can't be stored. |
| [misuse-separator-not-text](misuse-separator-not-text.kav) | misuse | negative | The separator `sep:` is a String, so a number there is refused. |
| [recipes-receipt](recipes-receipt.kav) | recipes | positive | A receipt prints each item and its price with `sep:`, then the total. |
| n/a | stages | | `print` writes the same text in `run` and `build`; what native code leaves out is `debug` (1.10) |
| [types-a-tensor-prints-as-a-record](types-a-tensor-prints-as-a-record.kav) | types | positive | A Tensor is a record, so it prints as one: its shape and its items |
| [types-handles-print-their-type](types-handles-print-their-type.kav) | types | positive | A Shared, a Weak and a Task print as their type's name in angle brackets, never what they hold (Known-bug) |
