# stream.sum

`s.sum(f)` reads the whole stream and adds up `f(item)`. See spec [2.22](../../../../docs/spec/02-types/22-streams.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-up](basic-add-up.kav) | basic | positive | sum(f) adds up f of each item as the stream is read. |
| n/a | forms | | One form: the method called on a stream (2.22) |
| n/a | layout | | Made by the tool from the other cases; a line break changes nothing here |
| n/a | inputs | | The sources (a list, a range, a variable, a field) are checked once in ../declare.cases.toml; the argument works as for the list method (14.2) |
| [types-float-prices](types-float-prices.kav) | types | positive | sum of a stream of Float gives a Float. |
| n/a | nest | | The basic case already uses the result inside `print` |
| [chain-reads-every-item](chain-reads-every-item.kav) | chain | positive | sum reads every item, each through map first. |
| n/a | places | | A stream lives only in a variable, a parameter, a result or a field (2.22): see ../declare.cases.toml, and ../declare-past.cases.toml for the places refused |
| n/a | mix | | The chain and recipes cases use it with other methods and statements, named in their `Uses:` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | `sum` over: empty, one-item, a-long-range, negatives |
| [misuse-no-lambda](misuse-no-lambda.kav) | misuse | negative | sum takes a lambda that gives the number to add. |
| [fails-past-the-largest-int](fails-past-the-largest-int.kav) | fails | failure | A running sum that goes past the largest Int panics. |
| [recipes-cart-total](recipes-cart-total.kav) | recipes | positive | Add up a shopping cart, each line's quantity times its price. |
| [recipes-paid-hours-of-a-week](recipes-paid-hours-of-a-week.kav) | recipes | positive | paid hours, overtime counted twice |
| [recipes-sum-of-even-squares](recipes-sum-of-even-squares.kav) | recipes | positive | squares of the even numbers of a range |
| n/a | stages | | The compile-time check of 1.8 covers `+ - *` written in the code, not `sum`, so even a list written in the code that overflows panics while running, at every stage (fails-past-the-largest-int) |
