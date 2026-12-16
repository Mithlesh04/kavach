# std.json.decode

`json.decode<T>(text) -> T ! JsonError`: a `T` read straight from JSON text, with no `Json` in between. It is strict: every field must fit its type, a missing field takes its default or `none`, and a field `T` doesn't have is skipped, or a problem when `unknown: JsonUnknown.Refuse` is given. It takes the same limits as `json.parse`. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-record](basic-a-record.kav) | basic | positive | JSON text read into a record |
| [conformance: json-decode-refuses-unknown-fields](../../../conformance/02-types/json-decode-refuses-unknown-fields.kav) | forms | conformance | with and without `unknown: JsonUnknown.Ignore` |
| [conformance: json-decode-in-generic-functions](../../../conformance/02-types/json-decode-in-generic-functions.kav) | forms | conformance | `decode<T>` of a type parameter |
| n/a | layout | | the text is one argument; a line break in it is the template's rule (1.7) |
| [inputs-text-from-a-parameter](inputs-text-from-a-parameter.kav) | inputs | positive | text from a parameter, given a filled-in template and a variable |
| [types.cases.toml](types.cases.toml) | types | positive, 13 rows | every kind of type: numbers, text, list, dict, optional, `Bytes`, `Json` |
| [types-fields-it-lacks.cases.toml](types-fields-it-lacks.cases.toml) | types | positive, 5 rows | unknown fields skipped in a list, a dict, an optional, a tuple |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | inside a template, after catch |
| [chain-filter-the-items](chain-filter-the-items.kav) | chain | positive | filter, map and join on what it gives |
| [places-in-a-match-arm](places-in-a-match-arm.kav) | places | positive | in the arms of a match |
| [mix-count-bad-lines](mix-count-bad-lines.kav) | mix | positive | in a for loop with a match on the result |
| [conformance: json-decode-into-records](../../../conformance/02-types/json-decode-into-records.kav) | mix | conformance | defaults, optionals and unions together |
| [mix-defaults-optional-and-stringify.cases.toml](mix-defaults-optional-and-stringify.cases.toml) | mix | positive, 7 rows | a default, an optional and a union with values, labelled with `match` and `if let`, written back with `stringify` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | defaults, empty list, `null`, Unicode, the largest and smallest `Int`, key order, white space |
| [edges-fields-it-lacks.cases.toml](edges-fields-it-lacks.cases.toml) | edges | positive, 8 rows | unknown fields skipped: first, nested, in a variant, `null`, a whole document, misspelled, in other capitals |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | its error must be handled |
| [conformance: json-decode-of-a-function-is-a-compile-error](../../../conformance/02-types/json-decode-of-a-function-is-a-compile-error.kav) | misuse | conformance | a type holding a function can't be decoded |
| [conformance: json-does-not-decode-into-an-unknown](../../../conformance/02-types/json-does-not-decode-into-an-unknown.kav) | misuse | conformance | nor can an `Unknown` |
| [fails-problem-at-its-path](fails-problem-at-its-path.kav) | fails | failure | a wrong type and a missing field, each at its path |
| [conformance: json-decode-lists-every-problem](../../../conformance/02-types/json-decode-lists-every-problem.kav) | fails | conformance | every problem, in order |
| [conformance: json-decode-checks-invariants](../../../conformance/02-types/json-decode-checks-invariants.kav) | fails | conformance | a broken invariant is a problem |
| [fails-refused-fields.cases.toml](fails-refused-fields.cases.toml) | fails | positive, 4 rows | with `JsonUnknown.Refuse`, each unknown field at its path |
| [fails-a-skipped-field-must-be-json.cases.toml](fails-a-skipped-field-must-be-json.cases.toml) | fails | positive, 4 rows | what is skipped must still be JSON, within the limits |
| [fails-a-refused-field-ends-main](fails-a-refused-field-ends-main.kav) | fails | failure | a refused field passed on by `main`: exit code 1 |
| [recipes-read-an-api-page](recipes-read-an-api-page.kav) | recipes | positive | one page of a web service's orders, its extra fields skipped |
| [recipes-load-a-todo-list](recipes-load-a-todo-list.kav) | recipes | positive | a to-do list read from JSON, defaults filled in |
| [recipes-reject-a-bad-request](recipes-reject-a-bad-request.kav) | recipes | positive | a request body accepted, or each problem named |
| [recipes-a-service-that-adds-fields](recipes-a-service-that-adds-fields.kav) | recipes | positive | a client reads a newer version of its service's answer |
| [recipes-refuse-a-misspelled-setting](recipes-refuse-a-misspelled-setting.kav) | recipes | positive | a misspelled setting reported |
| [stages-text-read-while-running](stages-text-read-while-running.kav) | stages | positive | text written in the program and the same text read while running give equal records |
| [conformance: json-decode-of-a-generic-is-checked-where-it-is-used](../../../conformance/02-types/json-decode-of-a-generic-is-checked-where-it-is-used.kav) | stages | conformance | a type parameter is checked while compiling, where it gets a real type |
