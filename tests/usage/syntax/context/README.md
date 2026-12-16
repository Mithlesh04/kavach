# context

`try call context "text"` puts a short explanation in front of the message of an error that `try` passes on. The error value is kept, so callers can still match on it. `context` is a keyword only after a `try` expression (1.6). Spec [5.7](../../../../docs/spec/05-errors.md#57-adding-context).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-adds-text-to-a-message](basic-adds-text-to-a-message.kav) | basic | positive | context in front of an Error's message |
| [forms-text-with-values-in-it](forms-text-with-values-in-it.kav) | forms | positive | context from a template string |
| [forms-a-call-that-gives-nothing](forms-a-call-that-gives-nothing.kav) | forms | positive | context on a call with no value |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | plain text, a template with a parameter and with a call, a template over lines, an escape |
| [types.cases.toml](types.cases.toml) | types | positive, 5 rows | an `Error` from a message, a variant with and without fields, a record |
| [types-the-error-used-as-itself.cases.toml](types-the-error-used-as-itself.cases.toml) | types | positive, 4 rows | printed with its context, used as the original `Int`, list, record, union |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | in an argument, a template, arithmetic, a `const`, an `if`, a `match` arm, a loop, a `return` |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 3 rows | the value feeds `upper`, `split` and `len`, `map` and `join` |
| [places-in-a-loop](places-in-a-loop.kav) | places | positive | context naming the line that failed |
| [mix-two-layers-keep-the-variant](mix-two-layers-keep-the-variant.kav) | mix | positive | two contexts stack, and match still sees the variant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | empty context text, Unicode, a success |
| [edges-empty-text](edges-empty-text.kav) | edges | positive | an empty context adds nothing |
| [fails-ends-main-with-the-context](fails-ends-main-with-the-context.kav) | fails | failure | `main` passes the error on, and the message printed holds the context |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | context without try |
| [recipes-name-the-file-that-failed](recipes-name-the-file-that-failed.kav) | recipes | positive | each settings file's name added to its error |
| [error-context](../../../conformance/05-errors/error-context.kav) | basic | conformance | context on a typed error |
| [match-on-an-error-names-its-type](../../../conformance/05-errors/match-on-an-error-names-its-type.kav) | mix | conformance | a match on an `Error` through context |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | `context` changes an error's message while running, the same at every stage |
