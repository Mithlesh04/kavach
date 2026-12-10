# stream.count

`s.count(f)` reads the whole stream and counts the items `f` is true for. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-matches](basic-count-matches.kav) | basic | positive | count(f) counts the items f is true for. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type but the floats (`x == 2.5` on a float worked out while running warns, 1.8), from an empty list, one item and many, and twice |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), from an empty list, one item and many |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-reads-every-item](chain-reads-every-item.kav) | chain | positive | count reads every item, each through map first. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `count` over: empty, one-item, a-range |
| [misuse-counted-twice](misuse-counted-twice.kav) | misuse | negative | A stream counted twice is read twice, so the second count is refused. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-error-lines](recipes-error-lines.kav) | recipes | positive | Count the lines of a log that start with ERROR. |
| [recipes-long-words-in-a-review](recipes-long-words-in-a-review.kav) | recipes | positive | words of a review at least so long |
| [recipes-lock-after-failed-logins](recipes-lock-after-failed-logins.kav) | recipes | positive | failed logins per user |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
