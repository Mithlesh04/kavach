# std.term.prompt_float

`term.prompt_float(question: String) -> Float?` asks for a number (`2.5`, `3`) ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). An answer that isn't one gets `Please type a number.` and the question again; at the end of input it gives `none`. A case without `Stdin:` reads an empty standard input, so the prompt meets the end of input at once; a case with `Stdin:` gives the answers. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-rate-with-a-default](basic-rate-with-a-default.kav) | basic | positive | A rate with a default for the end of input |
| [inputs-question-in-a-variable](inputs-question-in-a-variable.kav) | inputs | positive | The question kept in a variable |
| [nest-in-arithmetic](nest-in-arithmetic.kav) | nest | positive | The answer, or its default, inside arithmetic |
| [chain-then-abs](chain-then-abs.kav) | chain | positive | The answer's default made positive with `abs` |
| [edges-decimal-answer](edges-decimal-answer.kav) | edges | positive | `2.5` typed is read as a `Float` |
| [edges-whole-number-answer](edges-whole-number-answer.kav) | edges | positive | `3` typed is a number too, read as `3.0` |
| [misuse-answer-as-plain-float](misuse-answer-as-plain-float.kav) | misuse | negative | The answer is optional: it can't be kept as `Float` without a default |
| [recipes-split-a-bill](recipes-split-a-bill.kav) | recipes | positive | A bill typed at the prompt split three ways |
| [conformance: term-prompts-give-none-at-the-end-of-input](../../../conformance/14-standard-library/term-prompts-give-none-at-the-end-of-input.kav) | basic | positive | `none` at the end of input |
| not written | edges | | An answer that isn't a number, or `inf` and `nan`: the spec doesn't say whether `Please type a number.` ends its line, or whether those are numbers (open question) |
| n/a | forms, types | | One form; it takes text and gives `Float?` |
| n/a | places, mix | | Covered by the `recipes` case |
| n/a | fails | | It never fails: the end of input gives `none` |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.prompt_float` | stages | positive | under `kavach test` `io.read_line` gives `none` at once, so no test waits for an answer |
