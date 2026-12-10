# std.term.choose

`term.choose(question: String, options: [String]) -> Int?` prints `question` on a line, each option on a line of its own (`  1. tea`), then `Choose 1-2: `, and reads a number: it gives the index (from 0) of the option chosen, or `none` when the answer is not one of them or at the end of input ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-pick-a-drink](basic-pick-a-drink.kav) | basic | positive | The answer `2` from standard input picks the second option |
| n/a | forms, types | | One form; it takes text and `[String]` and gives `Int?` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-options-from-split](inputs-options-from-split.kav) | inputs | positive | the question from a template, the options from `split` |
| [nest-in-an-addition](nest-in-an-addition.kav) | nest | positive | the index inside `+ 1`, in a template |
| [chain-then-min](chain-then-min.kav) | chain | positive | `?.min(1)` on the index |
| [places-in-a-helper](places-in-a-helper.kav) | places | positive | inside a helper function |
| [mix-match-on-the-answer](mix-match-on-the-answer.kav) | mix | positive | a `match` with an arm for each option and a default arm |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 3 rows | in a `for` loop over a dict of options, a `while` loop that asks again, and a spawned task |
| [mix-variants-of-an-enum](mix-variants-of-an-enum.kav) | mix | positive | options from an enum's `all()` and `name()`, the chosen variant matched |
| [edges-end-of-input-gives-none](edges-end-of-input-gives-none.kav) | edges | positive | No answer at all gives `none` |
| [misuse-numbers-as-options](misuse-numbers-as-options.kav) | misuse | negative | The options are text |
| [misuse-answer-as-plain-int](misuse-answer-as-plain-int.kav) | misuse | negative | The answer is optional: it can't be kept as `Int` without a default |
| n/a | fails | | It never fails: an answer that is not an option gives `none` |
| [recipes-a-till](recipes-a-till.kav) | recipes | positive | items added from a menu until the end of input |
| [recipes-pick-a-size](recipes-pick-a-size.kav) | recipes | positive | a size chosen, its price looked up by the index |
| [recipes-a-wrong-answer-keeps-the-default](recipes-a-wrong-answer-keeps-the-default.kav) | recipes | positive | an answer not among the options gives `none`, so the first theme is used |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.choose` | stages | positive | under `kavach test` it gets no answer and gives `none` |
