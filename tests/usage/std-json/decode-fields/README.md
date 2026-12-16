# std.json.decode_fields

`json.decode_fields<T>(names, values) -> T ! JsonError`: a record `T` read from its fields' names and `Json` values, field `names[i]` from `values[i]`, as a database row has them. It reads them as `json.decode_value<T>` reads an object with those fields. Lists of different lengths are a panic; a name given twice is a problem. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-database-row](basic-a-database-row.kav) | basic | positive | a record from names and `Json` values |
| n/a | forms | | one form; `unknown:` is as in `decode_value`, shown in the mix conformance test |
| n/a | layout | | two list arguments; line breaks change nothing |
| [inputs-columns-from-a-header](inputs-columns-from-a-header.kav) | inputs | positive | names split from a header, values from `Json` literals |
| n/a | types | | `T` must be a record; each field is read as `decode_value` reads it: [decode/types.cases.toml](../decode/types.cases.toml) |
| [nest-read-a-field](nest-read-a-field.kav) | nest | positive | a field of its result read in place |
| [chain-back-to-json](chain-back-to-json.kav) | chain | positive | its record written back with `json.stringify` |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda given to map, one row at a time |
| [conformance: json-decode-fields-reads-each-value-as-decode-value-does](../../../conformance/02-types/json-decode-fields-reads-each-value-as-decode-value-does.kav) | mix | conformance | with defaults, problems and `unknown: JsonUnknown.Ignore` |
| [mix-rows-into-a-dict.cases.toml](mix-rows-into-a-dict.cases.toml) | mix | positive, 5 rows | rows in a `for` loop, a `match` keeps records in a dict by id |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | no fields, another order, `null`, Unicode, the largest `Int` |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | its error must be handled |
| [conformance: json-decode-fields-of-lists-of-different-lengths-panics](../../../conformance/02-types/json-decode-fields-of-lists-of-different-lengths-panics.kav) | fails | conformance | lists of different lengths panic |
| [conformance: json-decode-fields-refuses-a-name-given-twice](../../../conformance/02-types/json-decode-fields-refuses-a-name-given-twice.kav) | fails | conformance | a name given twice is a problem |
| [recipes-rows-of-a-query](recipes-rows-of-a-query.kav) | recipes | positive | the rows of a query made into records and summed |
| [recipes-users-from-database-rows](recipes-users-from-database-rows.kav) | recipes | positive | database rows made into users, broken rows reported |
| [recipes-settings-table](recipes-settings-table.kav) | recipes | positive | a settings table read into a record with defaults |
| [recipes-more-columns-than-fields](recipes-more-columns-than-fields.kav) | recipes | positive | a query's rows, with columns the record lacks |
| n/a | stages | | only `T` is checked while compiling; the names and values are read while running, whether written in the code or not |
