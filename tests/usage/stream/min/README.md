# stream.min

`s.min()` reads the whole stream and gives its smallest item, or `none`. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

Spec 2.22 says `min` on a stream is not built in native code yet: the cases that run it say `Only: interp`, and its tables say `only = "interp"`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-smallest](basic-smallest.kav) | basic | positive | min() gives the smallest item, or none for an empty stream. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | Takes no argument; the sources are checked once in ../declare.cases.toml |
| [types-text](types-text.kav) | types | positive | min of a stream of String gives the first text in order. |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-reads-every-item](chain-reads-every-item.kav) | chain | positive | min reads every item, each through map first. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `min` over: empty, one-item, negatives, a-range |
| [misuse-items-with-no-order](misuse-items-with-no-order.kav) | misuse | negative | min needs items with an order; anonymous records have none. |
| n/a | fails | | Reading a list or a range can't fail, and the method has no panic of its own; a failed read of a file belongs to std-fs (2.22) |
| [recipes-cheapest-price](recipes-cheapest-price.kav) | recipes | positive | Find the cheapest price, or 0 when there are no prices. |
| [recipes-earliest-morning-train](recipes-earliest-morning-train.kav) | recipes | positive | the earliest train after six |
| [recipes-cheapest-quote-then-by-name](recipes-cheapest-quote-then-by-name.kav) | recipes | positive | the cheapest quote, a tie decided by name |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
