# std.test.Gen.word

`gen.word() -> String` gives a word of 1 to 8 lowercase letters ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md)). `kavach test` seeds `Gen`, so a run can be repeated (11.9). These cases are generated tests: a type implements `Sample` with the method under test, and a function taking that type has an `ensure` the generated values must meet. Each expects `kavach test` to pass, or, for a misuse, the compiler to refuse it. `Sample` and `Gen` need no `use`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-handles](basic-handles.kav) | basic | positive | A handle made from a word is 2 to 9 characters long |
| n/a | forms | | it takes no arguments: one way to call it |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| n/a | inputs | | It takes no arguments |
| n/a | types | | takes nothing and gives a `String`; it has no type parameter |
| [nest-inside-an-email](nest-inside-an-email.kav) | nest | positive | The word inside a text expression |
| [chain-then-capitalize](chain-then-capitalize.kav) | chain | positive | `capitalize` on the word |
| [places-gen-in-a-lambda.cases.toml](../places-gen-in-a-lambda.cases.toml) | places | positive, 1 row | inside a lambda `map` runs, inside `sample`: row `word` |
| [mix-gen-with-match.cases.toml](../mix-gen-with-match.cases.toml) | mix | positive, 1 row | a `match` on what it gives picks a field: row `word` |
| [mix-gen-in-a-union-payload.cases.toml](../mix-gen-in-a-union-payload.cases.toml) | mix | positive, 1 row | fills a union variant's payload, chosen by an `if` on a row up to a module constant: row `word` |
| [mix-gen-in-a-loop-with-break.cases.toml](../mix-gen-in-a-loop-with-break.cases.toml) | mix | positive, 1 row | fills a list in a `for` loop a draw may `break`: row `word` |
| [conformance: test-gen-word-is-lowercase-letters](../../../conformance/14-standard-library/test-gen-word-is-lowercase-letters.kav) | edges | positive | 1 to 8 letters, all lowercase |
| [misuse-a-length](misuse-a-length.kav) | misuse | negative | It takes no length |
| n/a | fails | | it takes no arguments and always gives a value: nothing can fail |
| [recipes-user-names](recipes-user-names.kav) | recipes | positive | A user name from two words is lowercase and 3 to 17 characters |
| [recipes-a-heading-from-two-words](recipes-a-heading-from-two-words.kav) | recipes | positive | a heading from two words |
| [recipes-tags-of-a-post](recipes-tags-of-a-post.kav) | recipes | positive | different tags of a post |
| n/a | stages | | a `Gen` exists only while `kavach test` makes values (11.3); no other stage calls `sample` |
