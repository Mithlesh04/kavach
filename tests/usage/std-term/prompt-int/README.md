# std.term.prompt_int

`term.prompt_int(question: String) -> Int?` asks for a whole number ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). An answer that isn't one gets `Please type a whole number.` and the question again; at the end of input it gives `none`. A case without `Stdin:` reads an empty standard input, so the prompt meets the end of input at once; a case with `Stdin:` gives the answers. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-age-with-a-default](basic-age-with-a-default.kav) | basic | positive | An age with a default for the end of input |
| [conformance: term-prompts-give-none-at-the-end-of-input](../../../conformance/14-standard-library/term-prompts-give-none-at-the-end-of-input.kav) | basic | positive | `none` at the end of input |
| n/a | forms, types | | One form; it takes text and gives `Int?` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-question-in-a-variable](inputs-question-in-a-variable.kav) | inputs | positive | The question kept in a variable |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | The answer, or its default, inside arithmetic |
| [chain-then-clamp](chain-then-clamp.kav) | chain | positive | The answer's default clamped to a range |
| n/a | places | | Covered by the `recipes` case |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 7 rows | in a `match` on the optional with a guard, `if let` as a range's end, a lambda `map` calls, `while` with `break`, and a spawned task |
| [mix-contract-and-module-constant](mix-contract-and-module-constant.kav) | mix | positive | passed to a function with `require`, `ensure` and `example`; a module constant as the default |
| [edges-whole-number-answer](edges-whole-number-answer.kav) | edges | positive | A whole number typed is read as an `Int` |
| [edges-negative-answer](edges-negative-answer.kav) | edges | positive | A negative number typed is read as a negative `Int` |
| not written | edges | | An answer that isn't a whole number: the spec doesn't say whether `Please type a whole number.` ends its line (open question) |
| [misuse-answer-as-plain-int](misuse-answer-as-plain-int.kav) | misuse | negative | The answer is optional: it can't be kept as `Int` without a default |
| n/a | fails | | It never fails: the end of input gives `none` |
| [recipes-add-up-typed-numbers](recipes-add-up-typed-numbers.kav) | recipes | positive | Numbers typed are added up until the input ends |
| [recipes-times-table](recipes-times-table.kav) | recipes | positive | A number typed, its first three multiples printed |
| [recipes-quantities-for-a-cart](recipes-quantities-for-a-cart.kav) | recipes | positive | A quantity per item; the end of input counts as 0 |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.prompt_int` | stages | positive | under `kavach test` `io.read_line` gives `none` at once, so no test waits for an answer |
