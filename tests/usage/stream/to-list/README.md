# stream.to_list

`s.to_list()` reads the whole stream into a list. A list too big for memory panics: see [../limits-past.cases.toml](../limits-past.cases.toml). See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-every-item](basic-keep-every-item.kav) | basic | positive | to_list() reads the whole stream into a list. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | Takes no argument; the sources are checked once in ../declare.cases.toml |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type, from an empty list, one item and many |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-then-sort](chain-then-sort.kav) | chain | positive | Every item is read first, then the list is sorted. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `to_list` over: empty, one-item, a-range |
| [misuse-read-after-keeping](misuse-read-after-keeping.kav) | misuse | negative | to_list reads the stream, so reading it again is refused: use the list kept. |
| [misuse-file-lines-given-as-a-list](misuse-file-lines-given-as-a-list.kav) | misuse | negative | A file's lines are a stream, so a function that takes a list refuses them until to_list() keeps them all |
| n/a | fails | | A list past 1 GB panics: covered once for the group in ../limits-past.cases.toml |
| [recipes-top-three-scores](recipes-top-three-scores.kav) | recipes | positive | Keep every score as a list so it can be sorted, then take the top three. |
| [recipes-unique-visitors-of-a-log](recipes-unique-visitors-of-a-log.kav) | recipes | positive | each visitor once, sorted |
| [recipes-group-status-codes](recipes-group-status-codes.kav) | recipes | positive | status codes grouped after keeping them |
| n/a | stages | | The 1 GB limit is met while running, at every stage, even for a range written in the code (2.22, 5.6) |
