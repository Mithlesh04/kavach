# stream.join

`s.join(sep)` reads a stream of `String` or `Char` and gives the items with `sep` between them. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

Spec 2.22 says `join` on a stream is not built in native code yet: the cases that run it say `Only: interp`, and its tables say `only = "interp"`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-join-with-a-separator](basic-join-with-a-separator.kav) | basic | positive | join(sep) gives the text items with sep between them. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types-chars](types-chars.kav) | types | positive | join works on a stream of Char too. |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-after-filter-and-map](chain-after-filter-and-map.kav) | chain | positive | join reads what filter and map give, item by item. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `join` over: empty, one-item, three, unicode |
| [misuse-numbers](misuse-numbers.kav) | misuse | negative | join is for text and characters: a stream of Int is refused. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-one-csv-line](recipes-one-csv-line.kav) | recipes | positive | Trim each field and join the fields into one CSV line. |
| [recipes-an-sql-in-list](recipes-an-sql-in-list.kav) | recipes | positive | ids joined into an SQL `IN` list |
| [recipes-breadcrumb-of-a-path](recipes-breadcrumb-of-a-path.kav) | recipes | positive | a breadcrumb from a URL path |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
