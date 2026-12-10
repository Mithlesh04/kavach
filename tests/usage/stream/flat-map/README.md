# stream.flat_map

`s.flat_map(f)` gives a new stream of the items of each list `f(item)` gives, in order. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

Spec 2.22 says `flat_map` on a stream is not built in native code yet: the cases that run it say `Only: interp`, and its tables say `only = "interp"`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-each-item-twice](basic-each-item-twice.kav) | basic | positive | flat_map gives a new stream of the items each lambda's list holds, in order. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| n/a | types | | Any item type works, as for the list method of the same name (14.2) |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-items-come-out-before-the-next-read](chain-items-come-out-before-the-next-read.kav) | chain | positive | The items made from one item come out before the next item is read. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `flat_map` over: empty, one-item, a-range |
| [misuse-read-in-a-loop](misuse-read-in-a-loop.kav) | misuse | negative | A stream read inside a loop that comes round again is read twice, so it is refused. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-count-a-word-in-lines](recipes-count-a-word-in-lines.kav) | recipes | positive | Count how often a word appears across many lines, splitting each line into words. |
| [recipes-every-tag-once](recipes-every-tag-once.kav) | recipes | positive | every post's tags, each once |
| [recipes-seat-labels-of-each-row](recipes-seat-labels-of-each-row.kav) | recipes | positive | seat labels for each row |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
