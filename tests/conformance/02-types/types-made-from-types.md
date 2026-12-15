# 2. Types: types made from other types

Conformance tests for spec section [2.24 Types made from other types](../../../docs/spec/02-types/24-types-made-from-types.md): `without` and `only` on records, as types and as values, and on unions; `partial`; with the anonymous records of 2.14 they make. Part of the [02-types](README.md) list; format: [../README.md](../README.md).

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
| 2.24, 8.7 | [a-secret-field-fits-no-plain-one.kav](a-secret-field-fits-no-plain-one.kav) | A value with a `secret` field, made with `only` or `without`, fits no type where the field isn't `secret`. | compile error |
| 2.24, 8.7 | [a-plain-field-fits-no-secret-one.kav](a-plain-field-fits-no-secret-one.kav) | A record whose field isn't `secret` fits no type where it is; a literal written where the type is expected does. | compile error |
| 2.24, 8.7 | [changes-put-no-secret-in-a-plain-field.kav](changes-put-no-secret-in-a-plain-field.kav) | `x with changes` can't put a `secret` field of the changes in a field of `x` that isn't `secret`. | compile error |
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
| 2.24 | [made-types-decode-json-refusing-left-out-fields.kav](made-types-decode-json-refusing-left-out-fields.kav) | Decoding JSON into `User without password` never takes an object's `password`: it is skipped, or with `unknown: JsonUnknown.Refuse` a problem at that path. | runs |
| 2.24 | [made-types-have-a-json-schema-of-kept-fields.kav](made-types-have-a-json-schema-of-kept-fields.kav) | The JSON schema of a made type lists only the kept fields. | runs |
| 2.24 | [made-types-decode-json-with-default-values.kav](made-types-decode-json-with-default-values.kav) | Decoding JSON into a made type fills a kept field left out of the object with its default value. | runs |
| 2.24, 2.20 | [without-on-a-frozen-value-gives-one-not-frozen.kav](without-on-a-frozen-value-gives-one-not-frozen.kav) | `u.without(…)` on a frozen value gives a value that isn't frozen. | runs |
| 2.14 | [anonymous-records-print-fields-as-written.kav](anonymous-records-print-fields-as-written.kav) | An anonymous record prints its fields, and JSON writes them, in the order written; equality ignores the order. | runs |
| 2.14, 2.24 | [made-types-print-in-their-records-order.kav](made-types-print-in-their-records-order.kav) | A type made with `without` or `only` prints its fields in its record's order. | runs |
| 2.14 | [anonymous-record-fields-may-be-left-out.kav](anonymous-record-fields-may-be-left-out.kav) | A field written `note?: String` in an anonymous record type may be left out of a literal, and is `none`. | runs |
| 2.14 | [anonymous-record-optional-field-takes-a-plain-type.kav](anonymous-record-optional-field-takes-a-plain-type.kav) | `note?: String?` in an anonymous record type is a compile error. | compile error |
| 2.24 | [without-on-an-inline-union.kav](without-on-an-inline-union.kav) | `without` and `only` on an inline union keep some of its members; one left is that type, and the result fits where the union is expected. | runs |
| 2.24 | [union-forms-name-only-members-they-have.kav](union-forms-name-only-members-they-have.kav) | Each name after `without` or `only` on a union must be a member or variant; the message lists them. | compile error |
| 2.24 | [without-on-a-declared-unions-variants.kav](without-on-a-declared-unions-variants.kav) | `DbError without NotFound` holds the other variants' values; a name arm after variant arms holds it, and it fits where a `DbError` is expected. | runs |
| 2.24 | [a-whole-union-does-not-fit-its-form.kav](a-whole-union-does-not-fit-its-form.kav) | A whole `DbError` fits a form of it only when its variant is known; `try` of one is refused with a help line. | compile error |
| 2.24 | [a-match-on-a-union-form-covers-only-its-variants.kav](a-match-on-a-union-form-covers-only-its-variants.kav) | A `match` on a form covers only its variants, and `else` after `is` holds the union without that variant. | runs |
| 2.24 | [a-match-arm-for-a-left-out-variant-is-an-error.kav](a-match-arm-for-a-left-out-variant-is-an-error.kav) | An arm for a variant the form leaves out is a compile error. | compile error |
| 2.24, 2.12 | [union-forms-have-a-json-schema-of-kept-variants.kav](union-forms-have-a-json-schema-of-kept-variants.kav) | The JSON schema of a form of a declared union lists only the variants kept. | runs |
| 2.24 | [partial-fields-may-be-left-out.kav](partial-fields-may-be-left-out.kav) | `partial R` has every field one that may be left out; reading gives `T?`, and printing shows the fields given or cleared. | runs |
| 2.24 | [partial-has-tells-given-from-left-out.kav](partial-has-tells-given-from-left-out.kav) | `changes.has(f)` tells a field given or cleared from one left out; `changes.f = v` and `with { f: v }` give it. | runs |
| 2.24 | [with-applies-partial-changes.kav](with-applies-partial-changes.kav) | `x with changes` sets each field `changes` gave or cleared; a field left out keeps its value. | runs |
| 2.24, 7.3 | [with-partial-changes-checks-invariants.kav](with-partial-changes-checks-invariants.kav) | `x with changes` checks the type's invariants again. | panic |
| 2.24 | [partial-clears-only-optional-fields.kav](partial-clears-only-optional-fields.kav) | Only a field optional in `R` can be cleared in a `partial R`. | compile error |
| 2.24, 2.12 | [partial-decodes-json-merge-patch.kav](partial-decodes-json-merge-patch.kav) | JSON into a `partial` follows JSON Merge Patch, and writes back the same. | runs |
| 2.24 | [partial-is-not-a-record-with-optional-fields.kav](partial-is-not-a-record-with-optional-fields.kav) | A `partial` type is not the anonymous record written with `?:` fields. | compile error |
| 2.24, 2.12 | [partial-has-a-json-schema-of-no-required-field.kav](partial-has-a-json-schema-of-no-required-field.kav) | A `partial` type's schema requires no field, and allows `null` only where a field can be cleared. | runs |
| 2.24 | [an-empty-partial-is-written-as-empty-parens.kav](an-empty-partial-is-written-as-empty-parens.kav) | `()` where a `partial` type is wanted is its value with every field left out. | runs |
| 2.24, 2.12 | [json-refuses-a-left-out-variant-at-any-depth.kav](json-refuses-a-left-out-variant-at-any-depth.kav) | Decoding JSON into a form of a declared union refuses a variant it leaves out, wherever the form is in the type read. | runs |
