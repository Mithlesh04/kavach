# json.list

`j.list()` gives the items of an `Array` as a `[Json]?`. See spec [2.12](../../../../docs/spec/02-types/12-json.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-items-of-an-array](basic-items-of-an-array.kav) | basic | positive | The items of a Json `Array` |
| n/a | forms | | One form: a method call on a `Json` |
| n/a | layout | | No line break changes the call; the tool makes layout cases |
| n/a | inputs | | It takes no argument |
| n/a | types | | It gives a `[Json]?` only; other variants are in edges |
| [nest-in-a-for](nest-in-a-for.kav) | nest | positive | Looped over in a `for` |
| [chain-filter-and-join](chain-filter-and-join.kav) | chain | positive | `filter`, `map` and `join` on the items |
| [places-function-result](places-function-result.kav) | places | positive | A function that turns the items into text |
| [mix-enumerate](mix-enumerate.kav) | mix | positive | Numbered with `enumerate` |
| [mix-parallel-map-over-orders.cases.toml](mix-parallel-map-over-orders.cases.toml) | mix | positive, 5 rows | The items handed to `parallel_map`, results in order |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | Empty, nested, an object, text |
| [misuse-loop-over-an-optional](misuse-loop-over-an-optional.kav) | misuse | negative | A `for` over the optional itself |
| n/a | fails | | Reading a `Json` never fails (2.12): it gives `none` |
| [recipes-collect-emails](recipes-collect-emails.kav) | recipes | positive | Collect users' emails, skipping the missing ones |
| [recipes-rows-to-csv](recipes-rows-to-csv.kav) | recipes | positive | JSON rows of cells written as CSV |
| [recipes-tag-counts](recipes-tag-counts.kav) | recipes | positive | How often each tag is used across posts |
| [stages-known-and-parsed](stages-known-and-parsed.kav) | stages | positive | The same result on a `Json` known while compiling and one parsed while running |
