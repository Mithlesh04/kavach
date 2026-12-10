# stream.map

`s.map(f)` gives a new stream of `f(item)`. Nothing is read until the new stream is. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-double-each](basic-double-each.kav) | basic | positive | map gives a new stream of each item changed, kept here with to_list(). |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | a stream of every built-in value type but the floats (`x == 2.5` on a float worked out while running warns, 1.8), from an empty list, one item and many |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` warns (1.8), from an empty list, one item and many |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-each-item-through-every-step](chain-each-item-through-every-step.kav) | chain | positive | Each item goes through map and the loop body before the next item is read. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | `map` over: empty, one-item, a-range |
| [misuse-read-twice](misuse-read-twice.kav) | misuse | negative | map reads the stream it is called on, so reading that stream again is refused. |
| [fails-lambda-panics-midway](fails-lambda-panics-midway.kav) | fails | failure | A panic in map's lambda stops the run after the items before it have gone through every step. |
| [recipes-celsius-to-fahrenheit](recipes-celsius-to-fahrenheit.kav) | recipes | positive | Turn temperature readings in Celsius into Fahrenheit. |
| [recipes-cart-total-with-tax](recipes-cart-total-with-tax.kav) | recipes | positive | tax added to each price, then summed |
| [recipes-initials-of-names](recipes-initials-of-names.kav) | recipes | positive | initials of each name |
| n/a | stages | | No value of a stream is known while compiling, and a stream gives the same items, order and errors in the interpreter and native code (2.22), so no stage changes the result |
