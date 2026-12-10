# stream.filter

`s.filter(f)` gives a new stream of the items `f` is true for. Nothing is read until the new stream is. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-even](basic-keep-even.kav) | basic | positive | filter gives a new stream of the items that pass. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type but the floats (`x == 2.5` on a float worked out while running warns, 1.8), from an empty list, one item and many, and twice |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), from an empty list, one item and many |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-after-map](chain-after-map.kav) | chain | positive | An item that filter drops is read but never reaches the loop body. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `filter` over: empty, one-that-fails, a-range |
| [misuse-given-as-a-list](misuse-given-as-a-list.kav) | misuse | negative | What filter gives is a stream, not a list, so a list parameter refuses it. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-passing-marks](recipes-passing-marks.kav) | recipes | positive | Keep the marks that pass, 40 or more. |
| [recipes-orders-to-ship-today](recipes-orders-to-ship-today.kav) | recipes | positive | paid orders for one city |
| [recipes-settings-from-a-config-file](recipes-settings-from-a-config-file.kav) | recipes | positive | settings read from a config, comments left out |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
