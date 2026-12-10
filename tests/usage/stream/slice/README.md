# stream.slice

`s[a:b:step]` gives a new stream of some items. Its parts count from the start and its step is above 0; the end of the slice stops reading. `#k` and a negative step are compile errors. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

Spec 2.22 says slices of a stream are not built yet: every case here says `Known-bug: not built (spec 2.22)`, and every table row has a `known_bug` entry.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-items](basic-two-items.kav) | basic | positive | s[a:b] gives a stream of the items from a up to b. |
| n/a | forms | | The ways to write the parts (each left out or written) are rows of edges.cases.toml |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| n/a | types | | Any item type works, as for the list method of the same name (14.2) |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-the-rest-is-never-read](chain-the-rest-is-never-read.kav) | chain | positive | The end of a slice stops reading: the third item is never read. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Slices of the range 1 to 5: every-second, from-past-the-end, up-to-nothing, end-past-the-end |
| [misuse-count-from-the-end](misuse-count-from-the-end.kav) | misuse | negative | #k counts from the end, which a stream doesn't know until it is read, so it is refused. |
| [misuse-negative-step](misuse-negative-step.kav) | misuse | negative | A negative step needs the whole stream, so it is refused. |
| [fails-computed-step-of-zero](fails-computed-step-of-zero.kav) | fails | failure | A step worked out while running that is below 1 panics. |
| [recipes-one-page-of-results](recipes-one-page-of-results.kav) | recipes | positive | Show one page of products, two to a page, reading no further than that page. |
| [recipes-first-results-of-a-search](recipes-first-results-of-a-search.kav) | recipes | positive | the first results of a search |
| [recipes-every-nth-sample](recipes-every-nth-sample.kav) | recipes | positive | every nth sample of a range, summed |
| [stages-written-step-of-zero](stages-written-step-of-zero.kav) | stages | negative | A step of 0 written in the code is a compile error; worked out while running, it is a panic (fails-computed-step-of-zero). |
