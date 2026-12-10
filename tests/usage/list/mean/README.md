# list.mean

`items.mean(f: fn(T) -> N) -> Float?` gives the average of `f(item)`, or `none` for an empty list. It adds exactly, with no overflow, and divides once, so the result is the number nearest the true mean. Whole numbers and `Float` give a `Float`, `Float32` a `Float32`, `Decimal` a `Decimal` ([14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md#grouping-and-statistics)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-average-score](basic-average-score.kav) | basic | positive | the average score |
| n/a | forms | | it has one form: the method call |
| n/a | layout | | made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | `.field`, an Int field, division, negation |
| [nest-per-class](nest-per-class.kav) | nest | positive | mean inside map |
| [chain-after-filter](chain-after-filter.kav) | chain | positive | filter, then mean |
| n/a | places | | a method call is an expression: nest and recipes show it in lambdas, loops and functions |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 9 rows | if let over dict values, a match with a guard, a field after filter, an error function, a generic key, tasks, a method's closure, examples, a default argument from a constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one, opposites, halves, thirds, Int8 without overflow, exact floats, Decimal thirds |
| [misuse-average](misuse-average.kav) | misuse | negative | `average` |
| [misuse-no-lambda](misuse-no-lambda.kav) | misuse | negative | mean with no lambda |
| n/a | fails | | mean never overflows, and fails only where its lambda does |
| [recipes-average-rating](recipes-average-rating.kav) | recipes | positive | an average rating |
| [recipes-above-the-class-average](recipes-above-the-class-average.kav) | recipes | positive | the class average, and who scored above it |
| [recipes-average-order-per-month](recipes-average-order-per-month.kav) | recipes | positive | the average order value of each month |
| n/a | stages | | the spec checks none of its values while compiling (1.8 covers operators, indexes and `unwrap`, not this method), so a literal list and one worked out while running give the same result in every stage; an empty or too short literal list gives `none` while running, not a compile error |
| [conformance: mean-of-whole-numbers-is-a-float](../../../conformance/14-standard-library/mean-of-whole-numbers-is-a-float.kav) | types | positive | a Float, and none for an empty list |
| [conformance: mean-adds-exactly](../../../conformance/14-standard-library/mean-adds-exactly.kav) | edges | positive | huge floats and the largest Int |
| [conformance: mean-keeps-float32-and-decimal](../../../conformance/14-standard-library/mean-keeps-float32-and-decimal.kav) | types | positive | Float32 and Decimal |
| [conformance: mean-of-whole-numbers-is-not-a-whole-number](../../../conformance/14-standard-library/mean-of-whole-numbers-is-not-a-whole-number.kav) | misuse | negative | the mean given to an `Int?` |
| [conformance: average-names-mean](../../../conformance/14-standard-library/average-names-mean.kav) | misuse | negative | `avg` |
| [conformance: math-mean-is-a-list-method](../../../conformance/14-standard-library/math-mean-is-a-list-method.kav) | misuse | negative | `math.mean` |
