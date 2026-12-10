# text-builder.capacity

`TextBuilder.capacity(n) -> TextBuilder`: an empty builder with room for `n` bytes before it grows. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-room-not-text](basic-room-not-text.kav) | basic | positive | TextBuilder.capacity(n) makes an empty builder with room for n bytes. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-grows-past-it](inputs-grows-past-it.kav) | inputs | positive | A builder grows past its capacity when more text is pushed. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-records-and-defaults.cases.toml](mix-loops-records-and-defaults.cases.toml) | mix | positive, 5 rows | capacity filled in a loop, from a named argument default, inside a lambda, in a record method, from a dict get with ?? |
| [edges-zero](edges-zero.kav) | edges | positive | A capacity of 0 is an empty builder that still takes text. |
| [misuse-number-to-the-constructor](misuse-number-to-the-constructor.kav) | misuse | negative | TextBuilder(text) takes the text to start with; room is given with TextBuilder.capacity(n). |
| n/a | fails | | It never fails (2.18) |
| [recipes-rows-of-known-size](recipes-rows-of-known-size.kav) | recipes | positive | Make room up front for rows whose size is known, then build them. |
| [recipes-receipt-with-room](recipes-receipt-with-room.kav) | recipes | positive | Make room for a whole receipt up front, from the number of items, then build it. |
| [recipes-id-list-with-room](recipes-id-list-with-room.kav) | recipes | positive | Build a comma-separated list of ids for a request, reserving room for six bytes each. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
