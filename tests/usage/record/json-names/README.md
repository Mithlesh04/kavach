# record.json_names

The names a record's fields have in JSON: `kind: String as "type"` names one field (`as "userId" | "user_id"` gives it several, the first for writing), and `json camel` before a record's `{` names every field in camelCase, where a field's own `as` wins. A union variant's field takes `as` too. Code always uses the field's own name. Spec [2.12](../../../../docs/spec/02-types/12-json.md#json-names), [2.4](../../../../docs/spec/02-types/04-records.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-names-from-a-web-service](basic-names-from-a-web-service.kav) | basic | positive | `json camel` and one `as`, read and written |
| [conformance: as-names-a-field-in-json](../../../conformance/02-types/as-names-a-field-in-json.kav) | basic | conformance | `as` on one field, with a default and one left out |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 9 rows | `as` alone, with two names, before a default, on a field left out and an optional; `json camel`, with `as` over it, after a type parameter |
| n/a | layout | | made by the tool from the other cases; no line break changes what the words mean |
| [inputs-names-in-quotes.cases.toml](inputs-names-in-quotes.cases.toml) | inputs | positive, 13 rows | what the text may be: one letter, a keyword, capitals, a digit first, `@`, `$`, a dot, spaces, other scripts |
| [types.matrix.toml](types.matrix.toml) | types | positive, pairwise | each way to name a field × a value, a list and a dict × every built-in type |
| [types-union-fields.cases.toml](types-union-fields.cases.toml) | types | positive, 5 rows | a variant's fields: one name in two variants, a default, an optional, a record inside, and where `json camel` stops |
| [conformance: an-inline-union-stops-at-a-fields-own-name](../../../conformance/02-types/an-inline-union-stops-at-a-fields-own-name.kav) | types | conformance | no other member is taken in place of a misnamed one |
| [conformance: a-variants-field-takes-a-json-name](../../../conformance/02-types/a-variants-field-takes-a-json-name.kav) | types | conformance | a variant's field, and its problems |
| [conformance: inline-unions-read-json-names](../../../conformance/02-types/inline-unions-read-json-names.kav) | types | conformance | an inline union's member found by its JSON names |
| [types-several-names.matrix.toml](types-several-names.matrix.toml) | types | positive; matrix, pairwise | three names on a field of every type, plain, in a list and in a dict; each name read, the first written |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 9 rows | each record by its own names: in another record, a list, a dict, a tuple, an optional, itself; a dict's keys stay |
| [conformance: json-camel-is-for-the-record-it-is-on](../../../conformance/02-types/json-camel-is-for-the-record-it-is-on.kav) | nest | conformance | a generic page of records with and without names |
| [chain-changed-and-written-back](chain-changed-and-written-back.kav) | chain | positive | decoded, changed with `with` and written, in one chain |
| [places.cases.toml](places.cases.toml) | places | positive, 5 rows | from a module constant, a generic function, a lambda, a `match` arm, a task |
| [places-in-another-module](places-in-another-module.kav) | places | positive | a public record decoded and written in another module |
| [conformance: json-names-in-values-items-fields-and-texts](../../../conformance/02-types/json-names-in-values-items-fields-and-texts.kav) | places | conformance | `decode_value`, `items`, `decode_fields`, `decode_texts` |
| [conformance: a-field-takes-several-json-names](../../../conformance/02-types/a-field-takes-several-json-names.kav) | places | conformance | several names: `decode`, `stringify`, `schema`, `decode_fields`, `decode_texts`, `only` |
| [conformance: a-csv-takes-any-of-a-columns-json-names](../../../conformance/14-standard-library/a-csv-takes-any-of-a-columns-json-names.kav) | places | conformance | a CSV's header |
| [conformance: a-schema-has-the-json-names](../../../conformance/02-types/a-schema-has-the-json-names.kav) | places | conformance | `schema` and `describe` |
| [conformance: http-json-calls-use-json-names](../../../conformance/14-standard-library/http-json-calls-use-json-names.kav) | places | conformance | `read_json`, `get_json`, `post_json` |
| [conformance: csv-columns-have-the-json-names](../../../conformance/14-standard-library/csv-columns-have-the-json-names.kav) | places | conformance | a table's columns in a CSV |
| [conformance: spawn-process-passes-records-with-json-names](../../../conformance/09-concurrency/spawn-process-passes-records-with-json-names.kav) | places | conformance | a record sent to another process |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 5 rows | code uses the own names: taken apart, matched, sorted by, `members()`; `encode_texts` gives the values |
| [mix-options-of-a-command-line](mix-options-of-a-command-line.kav) | mix | positive | `cli.parse` takes the own name, `--page-size` |
| [mix-an-event-in-the-log](mix-an-event-in-the-log.kav) | mix | positive | a log line shows the own names |
| [conformance: types-made-from-a-record-keep-its-json-names](../../../conformance/02-types/types-made-from-a-record-keep-its-json-names.kav) | mix | conformance | `without`, `only` and `partial`, and a secret field |
| [mix-several-names.cases.toml](mix-several-names.cases.toml) | mix | positive, 7 rows | items of a list, a changed copy, a type made from the record, print, the schema, a CSV's header, a union's variant |
| [edges-camel-names.cases.toml](edges-camel-names.cases.toml) | edges | positive, 12 rows | the camelCase rule at its edges: one letter, digits, runs of `_`, `_` at an end, other scripts |
| [conformance: json-camel-names-every-field-in-camel-case](../../../conformance/02-types/json-camel-names-every-field-in-camel-case.kav) | edges | conformance | the rows of the spec's table |
| [conformance: json-and-camel-stay-ordinary-names](../../../conformance/02-types/json-and-camel-stay-ordinary-names.kav) | edges | conformance | `json` and `camel` as names |
| [edges-a-fields-own-name-in-the-data.cases.toml](edges-a-fields-own-name-in-the-data.cases.toml) | edges | positive, 14 rows | a field with another name in JSON, given by its own name: required, with a default, optional, in a list, inside another record |
| [misuse-one-name-for-two-fields.cases.toml](misuse-one-name-for-two-fields.cases.toml) | misuse | negative, 4 rows | a `json camel` name and an `as`, two `json camel` names, a second name, two `as` |
| [conformance: a-shared-or-repeated-json-name-is-an-error](../../../conformance/02-types/a-shared-or-repeated-json-name-is-an-error.kav) | misuse | conformance | a second name shared, and a name written twice |
| [misuse-words-out-of-order.cases.toml](misuse-words-out-of-order.cases.toml) | misuse | negative, 3 rows | `as` before the type, `camel` alone, `json camel` before the interface |
| [misuse-in-an-anonymous-record](misuse-in-an-anonymous-record.kav) | misuse | negative | an anonymous record has no other names |
| [misuse-the-json-name-in-code](misuse-the-json-name-in-code.kav) | misuse | negative | `u.userId` in code |
| [conformance: two-fields-with-one-json-name-are-an-error](../../../conformance/02-types/two-fields-with-one-json-name-are-an-error.kav) | misuse | conformance | two fields of a record or a variant |
| [conformance: a-json-name-cant-be-empty](../../../conformance/02-types/a-json-name-cant-be-empty.kav) | misuse | conformance | an empty name |
| [conformance: a-json-name-is-text-in-quotes](../../../conformance/02-types/a-json-name-is-text-in-quotes.kav) | misuse | conformance | a name with no quotes |
| [conformance: a-json-name-has-nothing-filled-in](../../../conformance/02-types/a-json-name-has-nothing-filled-in.kav) | misuse | conformance | a value filled in |
| [conformance: a-json-name-goes-before-the-default](../../../conformance/02-types/a-json-name-goes-before-the-default.kav) | misuse | conformance | `as` after the default |
| [conformance: after-json-comes-camel](../../../conformance/02-types/after-json-comes-camel.kav) | misuse | conformance | another word after `json` |
| [conformance: json-camel-goes-on-a-record](../../../conformance/02-types/json-camel-goes-on-a-record.kav) | misuse | conformance | `json camel` on a union |
| [conformance: a-camel-case-field-names-the-json-way](../../../conformance/02-types/a-camel-case-field-names-the-json-way.kav) | misuse | conformance | a field written `userId` |
| [conformance: json-names-are-part-of-a-made-type](../../../conformance/02-types/json-names-are-part-of-a-made-type.kav) | misuse | conformance | a made type given as a plain anonymous record |
| [misuse-several-names.cases.toml](misuse-several-names.cases.toml) | misuse | negative, 4 rows | a name twice, an empty one, one without quotes, one with a value filled in |
| [fails-at-the-json-name.cases.toml](fails-at-the-json-name.cases.toml) | fails | positive, 7 rows | a problem's path has the JSON names: nested, in a list, missing, the own name given, a name twice |
| [fails-data-from-before-the-names](fails-data-from-before-the-names.kav) | fails | positive | old data's own names are a problem, skipped with `JsonUnknown.Ignore`, or read by a second name |
| [conformance: a-fields-own-name-in-the-data-is-a-problem](../../../conformance/02-types/a-fields-own-name-in-the-data-is-a-problem.kav) | fails | conformance | an optional field, a default and a required one, each one problem |
| [conformance: two-json-names-of-a-field-at-once-are-a-problem](../../../conformance/02-types/two-json-names-of-a-field-at-once-are-a-problem.kav) | fails | conformance | two names of one field in the data |
| [conformance: an-invariants-problem-has-the-name-in-the-data](../../../conformance/02-types/an-invariants-problem-has-the-name-in-the-data.kav) | fails | conformance | a broken invariant's path, by a second name |
| [conformance: json-problems-name-the-data-then-the-field](../../../conformance/02-types/json-problems-name-the-data-then-the-field.kav) | fails | conformance | what each problem says |
| [fails-two-names-at-once.cases.toml](fails-two-names-at-once.cases.toml) | fails | positive, 7 rows | two names of one field in the data: a problem at the second, whatever `unknown:` says; from text, a `Json`, columns and texts |
| [recipes-read-issues-of-a-code-host](recipes-read-issues-of-a-code-host.kav) | recipes | positive | open bugs from a web service's answer |
| [recipes-a-product-as-linked-data](recipes-a-product-as-linked-data.kav) | recipes | positive | names that start with `@` |
| [recipes-a-field-renamed-in-code](recipes-a-field-renamed-in-code.kav) | recipes | positive | a field renamed, its data kept |
| [recipes-answer-a-payment-webhook](recipes-answer-a-payment-webhook.kav) | recipes | positive | a handler's request and answer |
| [recipes-rename-a-field-in-saved-data](recipes-rename-a-field-in-saved-data.kav) | recipes | positive | old and new lines read alike, each written with the new name |
| [stages-known-and-read-text](stages-known-and-read-text.kav) | stages | positive | text in the program and text read while running |

Not covered: an agent's journal (8.5) and `kavach.toml`, which no single program can show; gRPC is the conformance test [grpc-messages-ignore-json-names](../../../conformance/14-standard-library/grpc-messages-ignore-json-names.kav), and a private field the project [a-json-name-fills-no-private-field](../../../conformance/10-modules/a-json-name-fills-no-private-field/src/main.kav).
