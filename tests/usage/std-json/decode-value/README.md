# std.json.decode_value

`json.decode_value<T>(j) -> T ! JsonError`: a `T` read from the `Json` value `j`, as `json.decode` reads it from text: the same strict rules, the same problems, and `unknown: JsonUnknown.Refuse` too. Use it when a program has parsed a document already and reads one part of it as a type. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-part-of-a-document](basic-part-of-a-document.kav) | basic | positive | one part of a parsed document read into a record |
| [conformance: json-decode-refuses-unknown-fields](../../../conformance/02-types/json-decode-refuses-unknown-fields.kav) | forms | conformance | with and without `unknown: JsonUnknown.Ignore` |
| n/a | layout | | one argument; nothing about it changes with line breaks |
| [inputs-built-in-code](inputs-built-in-code.kav) | inputs | positive | a `Json` literal, and a value from `json.of` |
| n/a | types | | it reads every type `json.decode` reads, by the same rules: [decode/types.cases.toml](../decode/types.cases.toml) |
| [nest-in-a-call](nest-in-a-call.kav) | nest | positive | the receiver of a call, after catch |
| [chain-then-sum](chain-then-sum.kav) | chain | positive | filter and sum on the list it gives |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | in a lambda given to map |
| [mix-events-by-kind](mix-events-by-kind.kav) | mix | positive | in a for loop, with a match that picks the type |
| [mix-generic-total-with-a-bound.cases.toml](mix-generic-total-with-a-bound.cases.toml) | mix | positive, 5 rows | in a generic function with a `Number` bound, as `Int`, `Decimal` and `Float` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | `null`, empty array and object, `Json` itself, Unicode, an exponent |
| [edges-a-part-with-more-fields](edges-a-part-with-more-fields.kav) | edges | positive | unknown fields skipped in a list's objects |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | its error must be handled |
| [fails-missing-part-reads-null](fails-missing-part-reads-null.kav) | fails | failure | a key the document lacks is `Null`, which no record is |
| [conformance: json-decode-refuses-null-in-a-field-with-a-default](../../../conformance/02-types/json-decode-refuses-null-in-a-field-with-a-default.kav) | fails | conformance | `null` is not a missing field |
| [conformance: json-decode-text-booleans-arrays-and-objects-must-match](../../../conformance/02-types/json-decode-text-booleans-arrays-and-objects-must-match.kav) | fails | conformance | every kind must match |
| [recipes-unwrap-an-envelope](recipes-unwrap-an-envelope.kav) | recipes | positive | the users inside a reply's status and data fields |
| [recipes-webhook-events](recipes-webhook-events.kav) | recipes | positive | each webhook event's data read as its own type |
| [recipes-cart-inside-a-reply](recipes-cart-inside-a-reply.kav) | recipes | positive | a cart's items read from deep in a reply |
| [stages-literal-or-parsed](stages-literal-or-parsed.kav) | stages | positive | a `Json` literal and the same text parsed while running decode to equal records |
