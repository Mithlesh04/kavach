# 2. Types: types made from other types

Conformance tests for spec section [2.24 Types made from other types](../../../docs/spec/02-types/24-types-made-from-types.md): `without` and `only` on records, as types and as values. Part of the [02-types](README.md) list; format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.24 | [without-leaves-fields-out-of-a-type.kav](without-leaves-fields-out-of-a-type.kav) | `R without a, b` is an anonymous record of every field of `R` except `a` and `b`. | runs |
| 2.24 | [only-keeps-the-fields-named.kav](only-keeps-the-fields-named.kav) | `R only a, b` is the same type as the anonymous record of those fields written out. | runs |
| 2.24 | [made-types-name-only-fields-the-record-has.kav](made-types-name-only-fields-the-record-has.kav) | Each name after `without` or `only` must be a field of the record; the message lists its fields. | compile error |
| 2.24 | [made-types-name-each-field-once.kav](made-types-name-each-field-once.kav) | A field named twice after `without` or `only` is a compile error. | compile error |
| 2.24 | [without-must-leave-a-field.kav](without-must-leave-a-field.kav) | A `without` that leaves no field is a compile error. | compile error |
| 2.24 | [made-types-need-known-fields.kav](made-types-need-known-fields.kav) | `T without name` on a type parameter is a compile error. | compile error |
| 2.24 | [made-types-take-a-record-not-an-optional.kav](made-types-take-a-record-not-an-optional.kav) | An optional before `without` or `only` is a compile error whose help makes the result optional. | compile error |
| 2.24 | [made-types-from-a-generic-record.kav](made-types-from-a-generic-record.kav) | A form on a generic record takes its type arguments: `Pair<Int, String> without right` is `(left: Int)`. | runs |
| 2.24 | [made-types-keep-secret-fields.kav](made-types-keep-secret-fields.kav) | A `secret` field kept by `only` or `without` stays secret. | runs |
| 2.24 | [made-types-keep-default-values.kav](made-types-keep-default-values.kav) | A kept field with a default value, or one that may be left out, may be left out of a literal. | runs |
| 2.24 | [made-types-with-several-names-go-in-parentheses.kav](made-types-with-several-names-go-in-parentheses.kav) | Where a `,` could end the type, a form naming two or more fields is written in parentheses. | runs |
| 2.24 | [made-types-are-optional-in-parentheses.kav](made-types-are-optional-in-parentheses.kav) | An optional of a made type is written in parentheses, `(User without password)?`. | runs |
| 2.24 | [made-type-messages-show-its-fields.kav](made-type-messages-show-its-fields.kav) | A message shows a made type as written, then the fields it gives. | compile error |
| 2.24 | [typescript-utility-types-are-not-kavach.kav](typescript-utility-types-are-not-kavach.kav) | TypeScript's `Omit<User, "password">` is not a Kavach type; the help line shows the Kavach form. | compile error |
| 2.24 | [typescript-names-are-not-kavach-types.kav](typescript-names-are-not-kavach-types.kav) | TypeScript's `Pick` and the others, when the program declares no such type, are compile errors whose help shows the Kavach form. | compile error |
| 2.24 | [without-and-only-are-ordinary-names.kav](without-and-only-are-ordinary-names.kav) | `without` and `only` are keywords only inside a type; elsewhere they are ordinary names. | runs |
| 2.24 | [without-leaves-fields-out-of-a-value.kav](without-leaves-fields-out-of-a-value.kav) | `u.without(a)` gives the record value with those fields left out; `u.only(a)` with only those. | runs |
| 2.24 | [without-keeps-secret-fields-of-a-value.kav](without-keeps-secret-fields-of-a-value.kav) | `u.only(…)` keeps a `secret` field secret in the value it gives. | runs |
| 2.24 | [without-on-an-anonymous-record.kav](without-on-an-anonymous-record.kav) | `without` and `only` work on anonymous record values too. | runs |
| 2.24 | [without-names-fields-of-the-value.kav](without-names-fields-of-the-value.kav) | `u.without(…)` takes the names of fields the value has. | compile error |
| 2.24 | [a-whole-record-does-not-fit-a-made-type.kav](a-whole-record-does-not-fit-a-made-type.kav) | A whole record where a type made from it is expected is a compile error whose help names `.without(...)`. | compile error |
| 2.24 | [a-types-own-without-method-is-used.kav](a-types-own-without-method-is-used.kav) | A method the type declares itself named `without` is used instead of the built-in one. | runs |
| 2.24 | [made-types-decode-json-refusing-left-out-fields.kav](made-types-decode-json-refusing-left-out-fields.kav) | Decoding JSON into `User without password` refuses an object that holds `password`, at that path. | runs |
| 2.24 | [made-types-have-a-json-schema-of-kept-fields.kav](made-types-have-a-json-schema-of-kept-fields.kav) | The JSON schema of a made type lists only the kept fields. | runs |
| 2.24 | [made-types-decode-json-with-default-values.kav](made-types-decode-json-with-default-values.kav) | Decoding JSON into a made type fills a kept field left out of the object with its default value. | runs |
| 2.24, 2.20 | [without-on-a-frozen-value-gives-one-not-frozen.kav](without-on-a-frozen-value-gives-one-not-frozen.kav) | `u.without(…)` on a frozen value gives a value that isn't frozen. | runs |
