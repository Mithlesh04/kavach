# stream.find_index

`s.find_index(f)` gives the position of the first item `f` is true for, or `none`, and stops reading there. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

The misuse case with `findIndex` says `Known-bug: checker's other-language names don't cover Stream or Ring receivers`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-match-position](basic-first-match-position.kav) | basic | positive | find_index(f) gives the position of the first item f is true for. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type but the floats (`x == 2.5` on a float worked out while running warns, 1.8), from an empty list, one item and many, and none equal |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), from an empty list, one item and many |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-stops-at-the-first-match](chain-stops-at-the-first-match.kav) | chain | positive | find_index stops reading at the first match. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `find_index` over: empty, first-item, a-range |
| [misuse-javascript-name](misuse-javascript-name.kav) | misuse | negative | findIndex is JavaScript's name: Kavach's is find_index. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-first-hot-hour](recipes-first-hot-hour.kav) | recipes | positive | Find the first hour of the day hotter than 30 degrees. |
| [recipes-first-day-over-budget](recipes-first-day-over-budget.kav) | recipes | positive | the first day over a budget |
| [recipes-place-in-a-queue](recipes-place-in-a-queue.kav) | recipes | positive | how many are ahead of a ticket |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
