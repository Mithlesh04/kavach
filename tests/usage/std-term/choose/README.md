# std.term.choose

`term.choose(question: String, options: [String]) -> Int?` prints `question` on a line, each option on a line of its own (`  1. tea`), then `Choose 1-2: `, and reads a number: it gives the index (from 0) of the option chosen, or `none` when the answer is not one of them or at the end of input ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pick-a-drink](basic-pick-a-drink.kav) | basic | positive | The answer `2` from standard input picks the second option |
| [edges-end-of-input-gives-none](edges-end-of-input-gives-none.kav) | edges | positive | No answer at all gives `none` |
| [misuse-numbers-as-options](misuse-numbers-as-options.kav) | misuse | negative | The options are text |
| [misuse-answer-as-plain-int](misuse-answer-as-plain-int.kav) | misuse | negative | The answer is optional: it can't be kept as `Int` without a default |
| not written | inputs, nest, chain, places, recipes | | |
| n/a | forms, types | | One form; it takes text and `[String]` and gives `Int?` |
| n/a | fails | | It never fails: an answer that is not an option gives `none` |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.choose` | stages | positive | under `kavach test` it gets no answer and gives `none` |
