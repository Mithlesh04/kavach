# stream.enumerate

`s.enumerate()` gives a new stream of `(index, item)` pairs. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

Spec 2.22 says `enumerate` on a stream is not built in native code yet: the cases that run it say `Only: interp`, and its tables say `only = "interp"`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-index-and-item](basic-index-and-item.kav) | basic | positive | enumerate gives a stream of (index, item) pairs. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | Takes no argument; the sources are checked once in ../declare.cases.toml |
| n/a | types | | Any item type works, as for the list method of the same name (14.2) |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-pairs-made-as-items-are-read](chain-pairs-made-as-items-are-read.kav) | chain | positive | Each pair is made when its item is read, not before. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `enumerate` over: empty, one-item, a-range |
| [misuse-index-a-pair](misuse-index-a-pair.kav) | misuse | negative | What enumerate gives is a stream, which has no s[i]: keep it with to_list() first. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-numbered-list](recipes-numbered-list.kav) | recipes | positive | Print a shopping list with a number before each item, starting at 1. |
| [recipes-line-numbers-of-errors](recipes-line-numbers-of-errors.kav) | recipes | positive | the line numbers of a log's ERROR lines |
| [recipes-medals-for-the-first-three](recipes-medals-for-the-first-three.kav) | recipes | positive | medals by place, stopping after the third |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
