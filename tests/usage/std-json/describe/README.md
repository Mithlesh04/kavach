# std.json.describe

`json.describe(f) -> FnSchema`: the function `f` described: its name, doc comment (its lines joined by spaces, `""` when it has none), parameters with their schemas, the schemas of its result and error, the capabilities it `uses`, and its `example` clauses as text. Given a named function it is a constant worked out while compiling; given a function value it gives `FnSchema?`, `none` for a lambda. A parameter, result or error with no schema is a compile error for a named function. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-name-and-doc](basic-name-and-doc.kav) | basic | positive | a named function's name and doc comment |
| [conformance: json-describe-takes-function-values](../../../conformance/02-types/json-describe-takes-function-values.kav) | forms | conformance | a named function and a function value |
| n/a | layout | | one argument; line breaks change nothing |
| n/a | inputs | | a named function or a function value, both in forms and stages |
| [conformance: json-describe-describes-a-function](../../../conformance/02-types/json-describe-describes-a-function.kav) | types | conformance | parameter, result and error schemas |
| [nest-count-the-parameters](nest-count-the-parameters.kav) | nest | positive | its parameters counted inside a template |
| [nest-examples-as-written](nest-examples-as-written.kav) | nest | positive | its `examples`, each clause as written |
| [chain-parameter-names](chain-parameter-names.kav) | chain | positive | its parameters' names joined |
| [places-module-constant](places-module-constant.kav) | places | positive | a module constant |
| [conformance: json-describe-describes-a-function](../../../conformance/02-types/json-describe-describes-a-function.kav) | mix | conformance | with `uses`, `example` and an error type |
| [mix-a-list-of-handlers.cases.toml](mix-a-list-of-handlers.cases.toml) | mix | positive, 3 rows | a list of function values and a closure, with `if let` and `example` |
| [edges-no-doc-and-no-parameters](edges-no-doc-and-no-parameters.kav) | edges | positive | no doc, parameters, capabilities or examples |
| [edges-doc-over-two-lines](edges-doc-over-two-lines.kav) | edges | positive | a doc comment of two lines |
| [misuse-value-gives-an-optional](misuse-value-gives-an-optional.kav) | misuse | negative | a function value's description is optional |
| [conformance: json-describe-refuses-a-parameter-with-no-schema](../../../conformance/02-types/json-describe-refuses-a-parameter-with-no-schema.kav) | misuse | conformance | a parameter with no schema |
| n/a | fails | | it never fails while running: a type with no schema is refused while compiling |
| [recipes-help-for-commands](recipes-help-for-commands.kav) | recipes | positive | a help line for each command of a tool |
| [recipes-tools-for-a-model](recipes-tools-for-a-model.kav) | recipes | positive | each tool's name, doc and parameter count |
| [recipes-route-table-docs](recipes-route-table-docs.kav) | recipes | positive | a route table described, lambdas without docs |
| [stages-named-or-a-value](stages-named-or-a-value.kav) | stages | positive | named: known while compiling; a value: found while running |
