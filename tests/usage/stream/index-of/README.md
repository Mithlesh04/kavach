# stream.index_of

`s.index_of(x)` gives the position of the first item equal to `x`, or `none`, and stops reading there. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

Spec 2.22 says `index_of` on a stream is not built in native code yet: the cases that run it say `Only: interp`, and its tables say `only = "interp"`. The misuse case with `indexOf` says `Known-bug: checker's other-language names don't cover Stream or Ring receivers`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-position-of-a-value](basic-position-of-a-value.kav) | basic | positive | index_of(x) gives the position of the first item equal to x. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type, from an empty list, one item and many, and none equal |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-stops-when-found](chain-stops-when-found.kav) | chain | positive | index_of stops reading once it finds the value. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `index_of` over: empty, first-item, a-range, twice |
| [misuse-javascript-name](misuse-javascript-name.kav) | misuse | negative | indexOf is JavaScript's name: Kavach's is index_of. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-menu-position](recipes-menu-position.kav) | recipes | positive | Find where a command sits in a menu. |
| [recipes-next-track-of-a-playlist](recipes-next-track-of-a-playlist.kav) | recipes | positive | the track after the current one, wrapping round |
| [recipes-rank-on-a-leaderboard](recipes-rank-on-a-leaderboard.kav) | recipes | positive | a player's rank by points |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
