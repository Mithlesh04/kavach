# set.count

`s.count(test: fn(T) -> Bool) -> Int` gives how many values pass `test`, going through the values in insertion order, as for a list ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md)). Equal values are held once, so they count once.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-count-long](basic-count-long.kav) | basic | positive | long words, one given twice |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | named function, lambdas |
| [types.matrix.toml](types.matrix.toml) | types | positive, matrix | every built-in value type but the floats, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [types-float.matrix.toml](types-float.matrix.toml) | types | warning, matrix | `Float` and `Float32`, whose `==` with 2.5 warns (1.8); the sample alone, with another, and missing |
| [nest-in-template](nest-in-template.kav) | nest | positive | inside a template string |
| [chain-is-even](chain-is-even.kav) | chain | positive | count, then is_even |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-dict-of-sets-and-optional-chain.cases.toml](mix-dict-of-sets-and-optional-chain.cases.toml) | mix | positive, 5 rows | a dict of sets in a `for` loop, then `?.` and `??` on a missing key |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | empty, equal values, zeros, Unicode, optionals |
| [misuse-value-not-test](misuse-value-not-test.kav) | misuse | negative | a value given instead of a test |
| n/a | fails | | it fails only where its lambda does |
| [recipes-weekend-days-open](recipes-weekend-days-open.kav) | recipes | positive | weekend days a shop is open |
| [recipes-quiz-score](recipes-quiz-score.kav) | recipes | positive | a quiz scored right minus wrong |
| [recipes-busy-afternoons](recipes-busy-afternoons.kav) | recipes | positive | days labelled by their afternoon meetings |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so values known while compiling and values worked out while running give the same result in every stage |
| [conformance: sets-walk-like-lists](../../../conformance/14-standard-library/sets-walk-like-lists.kav) | basic | positive | count on numbers |
