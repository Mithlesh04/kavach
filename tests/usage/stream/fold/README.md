# stream.fold

`s.fold(start, f)` reads a stream to its end and makes one value from its items, each worked on before the next is read ([2.22](../../../../docs/spec/02-types/22-streams.md), [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-total-length](basic-total-length.kav) | basic | positive | fold reads a stream to its end and gives one value, the letters of all its names. |
| n/a | forms | | it has one form; the functions it takes are in [list/fold](../../list/fold/README.md) |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | a list and a range given as the stream are in edges, a file's lines in recipes |
| n/a | types | | the item and result types are in [list/fold](../../list/fold/README.md) |
| n/a | nest | | a stream is read once and can't be used by a lambda (2.22), so a fold over one stands alone |
| [chain-item-by-item](chain-item-by-item.kav) | chain | positive | On a stream, each item goes through map and into fold before the next one is read. |
| n/a | places | | a stream is a parameter or a variable (2.22), as these cases have it |
| n/a | mix | | with errors in fails, with a dict in recipes |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | no items, one, a range, a filtered list with none left |
| [misuse-read-again-after-fold](misuse-read-again-after-fold.kav) | misuse | negative | fold reads the stream, and a stream is read once: to read it again, keep it as a list first. |
| [fails-the-first-error-ends-the-reading](fails-the-first-error-ends-the-reading.kav) | fails | positive | A function that can fail ends the fold at its first error: the items after it are never read. |
| [recipes-the-busiest-hour-of-a-log](recipes-the-busiest-hour-of-a-log.kav) | recipes | positive | A log is read line by line, and fold keeps the requests of each hour, so no more than the counts is held in memory. |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so known values and values worked out while running give the same result in every stage |
