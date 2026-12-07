# std.term.choose

`term.choose(question: String, options: [String]) -> Int?` prints `question` and the options, numbered from 1, and asks for a number: it gives the index (from 0) of the option chosen, or `none` when the answer is not one of them ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). It needs `Console`, a default capability.

**No positive case yet.** A case must match everything the program prints, and the spec doesn't say how the options are laid out (`1. tea`, `1) tea`, on one line or several), what is printed before the answer is read, or what `choose` gives at the end of input. `Stdin:` can give the answer, but the printed text is still unknown. These are open questions for 14.13.

| Case | Category | Check | About |
|---|---|---|---|
| [misuse-numbers-as-options](misuse-numbers-as-options.kav) | misuse | negative | The options are text |
| [misuse-answer-as-plain-int](misuse-answer-as-plain-int.kav) | misuse | negative | The answer is optional: it can't be kept as `Int` without a default |
| not written | basic, inputs, nest, chain, places, edges, recipes | | Need the printed layout of the options (open question) |
| n/a | forms, types | | One form; it takes text and `[String]` and gives `Int?` |
| n/a | fails | | It never fails: an answer that is not an option gives `none` |
| n/a | stages | | the spec doesn't say what `choose` gives at the end of input (open question in the group README) |
