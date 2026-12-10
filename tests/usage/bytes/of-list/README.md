# bytes.of_list

`Bytes.of_list<T>(xs: [T], big_endian: Bool = false) -> Bytes`: the bytes of every number in `xs`, in order. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-of-list-gives-a-lists-bytes](../../../conformance/02-types/bytes-of-list-gives-a-lists-bytes.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-uint8](basic-uint8.kav) | basic | positive | Bytes.of_list gives the bytes of every number in a list. |
| n/a | forms | | One form; `big_endian:` by name is in the edges rows |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable](inputs-variable.kav) | inputs | positive | Bytes.of_list takes a list from a variable. |
| n/a | types | | Each number type `T` is covered by the edges rows and the conformance test linked above |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | The length of Bytes.of_list is worked out inside a template. |
| [chain-then-as-list](chain-then-as-list.kav) | chain | positive | as_list reads back what Bytes.of_list gave. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-lines-and-records.cases.toml](mix-with-lines-and-records.cases.toml) | mix | positive, 6 rows | of_list of word lengths, numbers read from lines with catch, record fields through flat_map, dict values, read back through if let, and an empty list |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-text-list](misuse-text-list.kav) | misuse | negative | Bytes.of_list takes a list of numbers, not text. |
| n/a | fails | | It never fails: the list's type is checked while compiling |
| [recipes-save-points-with-a-count](recipes-save-points-with-a-count.kav) | recipes | positive | Write a list of points as a count followed by the numbers, ready to save. |
| [recipes-save-a-path](recipes-save-a-path.kav) | recipes | positive | Save a drawn path as big-endian 16-bit x and y pairs, ready to write to a file. |
| [recipes-pack-rgb-pixels](recipes-pack-rgb-pixels.kav) | recipes | positive | Pack a row of RGB pixels into bytes for an image file, then read one pixel back. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
