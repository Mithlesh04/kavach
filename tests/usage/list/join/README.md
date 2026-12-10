# list.join

`items.join(sep: String) -> String` gives the items of a `[String]` or a `[Char]` with `sep` between them: `["a", "b"].join("-")` is `"a-b"` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-words-with-comma](basic-words-with-comma.kav) | basic | positive | three words with `", "` |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | separator as a literal, a sum, a Char made text, a call result |
| [inputs-parameter-separator](inputs-parameter-separator.kav) | inputs | positive | separator from a parameter, list from `chars()` |
| n/a | types | | the item types it takes are in edges and in the group's shapes matrix |
| [nest-rows-in-map](nest-rows-in-map.kav) | nest | positive | join inside map, then join the rows |
| [chain-split-reverse-join](chain-split-reverse-join.kav) | chain | positive | split, reverse, join |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 10 rows | a chain over records, `match` arms, optional items with `??`, a `for` over a dict, an error function with `try`, a generic bound, Chars in a `for`, tasks, a method with a default, a test block |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | Unicode, long separator, empty items, separator inside items, Chars |
| [misuse-no-separator](misuse-no-separator.kav) | misuse | negative | `join()` with no separator |
| n/a | fails | | join never fails while running |
| [recipes-write-csv-lines](recipes-write-csv-lines.kav) | recipes | positive | CSV lines |
| [recipes-build-a-url-path](recipes-build-a-url-path.kav) | recipes | positive | clean path parts joined into a URL path |
| [recipes-names-in-a-sentence](recipes-names-in-a-sentence.kav) | recipes | positive | names joined with commas and a last 'and' |
| n/a | stages | | it has no `require` on a number and never fails itself, so values known while compiling give nothing different from values worked out while running (1.8, 7.7) |
| [conformance: list-join-of-empty-and-one-item](../../../conformance/14-standard-library/list-join-of-empty-and-one-item.kav) | edges | positive | empty list, one item, empty items |
| [conformance: join-needs-text-items](../../../conformance/14-standard-library/join-needs-text-items.kav) | misuse | negative | join of a `[Int]` |
| [conformance: chars-join-and-text-contains-a-char](../../../conformance/14-standard-library/chars-join-and-text-contains-a-char.kav) | inputs | positive | a `[Char]` joins into text |
| [conformance: list-methods](../../../conformance/14-standard-library/list-methods.kav) | basic | positive | `["a", "b", "c"].join("-")` |
