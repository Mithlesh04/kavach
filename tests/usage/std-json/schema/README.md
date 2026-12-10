# std.json.schema

`json.schema<T>() -> Json`: the [JSON Schema](https://json-schema.org) of `T`, as a `Json`: what `ask<T>` sends a model (8.4). A record is an object with its fields in declared order and its required fields listed, an optional an `anyOf` with `null`, a union an `anyOf` of its variants. Doc comments become descriptions, and secret fields are `"writeOnly": true`. A `Json` value is `{}`, any JSON value. A type with no schema (a set, a tuple, a dict with other keys, a function, a record or union that holds itself) is a compile error. Spec [2.12](../../../../docs/spec/02-types/12-json.md#stdjson).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-record](basic-a-record.kav) | basic | positive | a record's schema: its type and required fields |
| n/a | forms | | one form: a type argument and no value |
| n/a | layout | | it takes no value; line breaks change nothing |
| n/a | inputs | | it takes no value, only a type: types shows each kind |
| [types.cases.toml](types.cases.toml) | types | positive, 7 rows | numbers, text, lists, a list of lists, an optional |
| [types-anonymous-record-in-written-order](types-anonymous-record-in-written-order.kav) | types | positive | an anonymous record's fields in the order written |
| [conformance: json-schema-of-maps-and-numbers](../../../conformance/02-types/json-schema-of-maps-and-numbers.kav) | types | conformance | dicts, sized integers, `Decimal`, `Bool` |
| [conformance: anonymous-records-have-a-json-schema](../../../conformance/02-types/anonymous-records-have-a-json-schema.kav) | types | conformance | anonymous records |
| [conformance: generic-records-have-a-json-schema](../../../conformance/02-types/generic-records-have-a-json-schema.kav) | types | conformance | generic records |
| [conformance: json-schema-of-a-json-value-is-any-value](../../../conformance/02-types/json-schema-of-a-json-value-is-any-value.kav) | types | conformance | a `Json` value is `{}`, alone or as a field |
| [nest-read-a-field-type](nest-read-a-field-type.kav) | nest | positive | read three keys deep in one expression |
| [nest-properties-of-a-record](nest-properties-of-a-record.kav) | nest | positive | its `properties`, in declared order |
| [chain-count-required](chain-count-required.kav) | chain | positive | the required list counted |
| [places-module-constant](places-module-constant.kav) | places | positive | a module constant |
| [conformance: json-schema-describes-types](../../../conformance/02-types/json-schema-describes-types.kav) | places | conformance | inside a generic function |
| [conformance: json-schema-carries-doc-comments](../../../conformance/02-types/json-schema-carries-doc-comments.kav) | mix | conformance | with doc comments |
| [conformance: json-schema-marks-secret-fields](../../../conformance/02-types/json-schema-marks-secret-fields.kav) | mix | conformance | with a secret field |
| [mix-kinds-of-the-properties.cases.toml](mix-kinds-of-the-properties.cases.toml) | mix | positive, 4 rows | its properties in a `for` loop, matched with a guard |
| [edges-a-record-with-no-fields](edges-a-record-with-no-fields.kav) | edges | positive | no properties, nothing required |
| [edges-no-other-fields](edges-no-other-fields.kav) | edges | positive | `"additionalProperties"` is `false` |
| [conformance: json-schema-of-variants-with-values](../../../conformance/02-types/json-schema-of-variants-with-values.kav) | edges | conformance | variants that carry values |
| [misuse-a-set](misuse-a-set.kav) | misuse | negative | a set has no schema |
| [conformance: json-schema-of-a-tuple-is-a-compile-error](../../../conformance/02-types/json-schema-of-a-tuple-is-a-compile-error.kav) | misuse | conformance | nor has a tuple |
| [conformance: json-schema-of-a-map-with-other-keys-is-a-compile-error](../../../conformance/02-types/json-schema-of-a-map-with-other-keys-is-a-compile-error.kav) | misuse | conformance | nor a dict with other keys |
| [conformance: json-schema-of-a-type-that-holds-itself-is-a-compile-error](../../../conformance/02-types/json-schema-of-a-type-that-holds-itself-is-a-compile-error.kav) | misuse | conformance | nor a record or union that holds itself |
| n/a | fails | | it never fails while running: a type with no schema is refused while compiling |
| [recipes-list-required-fields](recipes-list-required-fields.kav) | recipes | positive | the fields a form needs, for its user |
| [recipes-form-inputs-from-a-type](recipes-form-inputs-from-a-type.kav) | recipes | positive | a form input for each field, from its schema type |
| [recipes-missing-required-fields](recipes-missing-required-fields.kav) | recipes | positive | the required fields a body leaves out |
| n/a | stages | | it is worked out from a type alone; no value known or unknown reaches it |
