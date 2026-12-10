# std.json.parse

`json.parse(text, comments: false, max_depth: 128, max_bytes: 64_000_000, max_fields: 100_000) -> Json ! JsonError`: the `Json` value written in `text`, which must be standard JSON (RFC 8259); `comments: true` also takes JSONC. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-an-object](basic-read-an-object.kav) | basic | positive | parse reads JSON text into a Json whose fields can be read |
| [conformance: json-comments-only-when-asked](../../../conformance/02-types/json-comments-only-when-asked.kav) | forms | conformance | `comments: true` takes JSONC; plain parse refuses it |
| [conformance: json-limits-can-be-raised-up-to-a-cap](../../../conformance/02-types/json-limits-can-be-raised-up-to-a-cap.kav) | forms | conformance | `max_depth:` raised, up to its cap |
| [forms-a-lower-max-depth](forms-a-lower-max-depth.kav) | forms | positive | `max_depth:` lowered |
| n/a | layout | | the text is one argument; a line break in it is the template's rule (1.7), not parse's |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | a template in place, a variable, a filled-in template, a call result, joined parts |
| n/a | types | | parse takes only a `String` and gives only a `Json`; the kinds of value inside are in [json/](../../json/README.md) |
| [nest-index-the-result](nest-index-the-result.kav) | nest | positive | indexed in the same expression, after catch |
| [chain-read-a-deep-field](chain-read-a-deep-field.kav) | chain | positive | two keys deep, then a text method |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside a lambda given to map |
| [mix-match-each-kind](mix-match-each-kind.kav) | mix | positive | in a for loop, with a match on the variant |
| [mix-in-spawned-tasks.cases.toml](mix-in-spawned-tasks.cases.toml) | mix | positive, 4 rows | in two spawned tasks waited for in order, with `return` from `catch` and a guard |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | empty object, white space, big number, exponent, -0.0, Unicode, an escape, key order |
| [conformance: json-numbers-keep-their-digits](../../../conformance/02-types/json-numbers-keep-their-digits.kav) | edges | conformance | numbers keep their digits |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | its error must be handled |
| [conformance: json-parse-refuses-text-that-is-not-standard-json](../../../conformance/02-types/json-parse-refuses-text-that-is-not-standard-json.kav) | misuse | conformance | text that is not standard JSON is a `Syntax` error |
| [fails-name-the-error](fails-name-the-error.kav) | fails | failure | cut short, too deep, a key twice |
| [conformance: json-limits-stop-hostile-text](../../../conformance/02-types/json-limits-stop-hostile-text.kav) | fails | conformance | the limits on hostile text |
| [recipes-settings-with-defaults](recipes-settings-with-defaults.kav) | recipes | positive | a settings file with comments, with defaults |
| [recipes-count-log-levels](recipes-count-log-levels.kav) | recipes | positive | JSON log lines counted by level, bad lines skipped |
| [recipes-check-the-port](recipes-check-the-port.kav) | recipes | positive | a port read from a config with comments, and checked |
| [stages-text-read-while-running](stages-text-read-while-running.kav) | stages | positive | text written in the program and the same text read while running give equal values: nothing is parsed while compiling |
