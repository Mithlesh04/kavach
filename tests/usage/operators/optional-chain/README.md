# operator.optional-chain

`x?.field` and `x?.method(args)` read through an optional: `none` when `x` is `none`, else the result as an optional. Optionals don't nest.

Spec: [2.7 Optionals](../../../../docs/spec/02-types/07-optionals.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/02-types](../../../conformance/02-types/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-field](basic-field.kav) | basic | positive | `x?.field` reads a field through an optional: none when x is none. |
| [types-method-on-text](types-method-on-text.kav) | types | positive | `?.` calls a method on an optional String, giving an optional result. |
| [types-optional-field](types-optional-field.kav) | types | positive | Optionals don't nest: `?.` on a field that is itself optional gives one optional, none when either is. |
| [nest-into-dicts](nest-into-dicts.kav) | nest | positive | A chain of `?.` reads into nested dicts, and `??` gives a default at the end. |
| [edges-empty-text](edges-empty-text.kav) | edges | positive | An optional that holds empty text is present, so `?.len()` gives 0, not none. |
| [misuse-optional-to-plain](misuse-optional-to-plain.kav) | misuse | negative | `user?.name` is an optional, so it can't go where a plain String is wanted without a default. |
| [recipes-shipping-city](recipes-shipping-city.kav) | recipes | positive | A chain of `?.` reads a customer's city when both the customer and the address may be missing. |
| n/a | stages | | whether the value is `none` is a value of the run; the spec gives `?.` no rule that changes with the stage (2.7) |
