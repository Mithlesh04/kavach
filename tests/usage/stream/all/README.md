# stream.all

`s.all(f)` is `true` when `f` is true for every item, and stops reading at the first that fails. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

The misuse case with `every` says `Known-bug: checker's other-language names don't cover Stream or Ring receivers`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-one-passes](basic-every-one-passes.kav) | basic | positive | all(f) is true when f is true for every item. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type but the floats (`x == 2.5` on a float worked out while running warns, 1.8), from an empty list, one item and many |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), from an empty list, one item and many |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-stops-at-the-first-fail](chain-stops-at-the-first-fail.kav) | chain | positive | all stops reading at the first item that fails. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `all` over: empty, one-that-passes, one-fails, a-range |
| [misuse-javascript-every](misuse-javascript-every.kav) | misuse | negative | every is JavaScript's name: Kavach's is all. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-every-guest-is-an-adult](recipes-every-guest-is-an-adult.kav) | recipes | positive | Check that every guest is 18 or older before letting the group in. |
| [recipes-every-sensor-in-range](recipes-every-sensor-in-range.kav) | recipes | positive | every reading of a batch in range, an empty batch too |
| [recipes-rows-of-a-csv-upload](recipes-rows-of-a-csv-upload.kav) | recipes | positive | every CSV row as wide as the header |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
