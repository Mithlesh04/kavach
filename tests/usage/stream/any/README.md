# stream.any

`s.any(f)` is `true` when `f` is true for some item, and stops reading at the first. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

The misuse case with `some` says `Known-bug: checker's other-language names don't cover Stream or Ring receivers`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-passes](basic-one-passes.kav) | basic | positive | any(f) is true when f is true for some item. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type but the floats (`x == 2.5` on a float worked out while running warns, 1.8), from an empty list, one item and many, and none equal |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), from an empty list, one item and many |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-stops-at-the-answer](chain-stops-at-the-answer.kav) | chain | positive | any stops reading at the first item that passes. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `any` over: empty, one-that-fails, a-range, none-pass |
| [misuse-javascript-some](misuse-javascript-some.kav) | misuse | negative | some is JavaScript's name: Kavach's is any. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-needs-restock](recipes-needs-restock.kav) | recipes | positive | Say to order more when any shelf has run out. |
| [recipes-hold-a-message-with-a-blocked-word](recipes-hold-a-message-with-a-blocked-word.kav) | recipes | positive | a message held when any word is blocked |
| [recipes-a-late-delivery](recipes-a-late-delivery.kav) | recipes | positive | any delivery past a grace period, `none` as on time |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
