# std.test.Gen.word

`gen.word() -> String` gives a word of 1 to 8 lowercase letters ([spec 14.7](../../../../docs/spec/14-standard-library/07-test.md)). `kavach test` seeds `Gen`, so a run can be repeated (11.9). These cases are generated tests: a type implements `Sample` with the method under test, and a function taking that type has an `ensure` the generated values must meet. Each expects `kavach test` to pass, or, for a misuse, the compiler to refuse it. `Sample` and `Gen` need no `use`.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-handles](basic-handles.kav) | basic | positive | A handle made from a word is 2 to 9 characters long |
| n/a | inputs | | It takes no arguments |
| [nest-inside-an-email](nest-inside-an-email.kav) | nest | positive | The word inside a text expression |
| [chain-then-capitalize](chain-then-capitalize.kav) | chain | positive | `capitalize` on the word |
| [misuse-a-length](misuse-a-length.kav) | misuse | negative | It takes no length |
| [conformance: test-gen-word-is-lowercase-letters](../../../conformance/14-standard-library/test-gen-word-is-lowercase-letters.kav) | edges | positive | 1 to 8 letters, all lowercase |
| [recipes-user-names](recipes-user-names.kav) | recipes | positive | A user name from two words is lowercase and 3 to 17 characters |
| n/a | stages | | a `Gen` exists only while `kavach test` makes values (11.3); no other stage calls `sample` |
