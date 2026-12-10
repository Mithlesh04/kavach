# std.term.prompt

`term.prompt(question: String) -> String?` prints `question` and a space, and gives the line typed, or `none` at the end of input ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). It reads standard input with `io.read_line` (14.6), whether or not it is a terminal. A case without `Stdin:` reads an empty standard input, so the prompt meets the end of input at once; a case with `Stdin:` gives the answers. What is read is not shown, and the question has no line end, so what the program prints next follows it on the same line. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-greet-with-a-default](basic-greet-with-a-default.kav) | basic | positive | A name with a default for the end of input |
| [conformance: term-prompts-give-none-at-the-end-of-input](../../../conformance/14-standard-library/term-prompts-give-none-at-the-end-of-input.kav) | basic | positive | Every prompt gives `none` at the end of input |
| n/a | forms, types | | One form; it takes and gives only text |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | The question as a variable, an expression and a method result |
| [nest-split-the-answer](nest-split-the-answer.kav) | nest | positive | The answer, or its default, split into a list |
| [chain-trim-then-capitalize](chain-trim-then-capitalize.kav) | chain | positive | The answer's default trimmed and capitalized |
| n/a | places | | Covered by the `recipes` and `edges` cases |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 11 rows | in `if`/`else`, a `match` on the optional with a guard, `while` with `break`, `for` over a range with `continue`, `if let`, `?.` and `??`, a closure `map` calls, a dict and a tuple printed whole, and a spawned task |
| [mix-record-with-an-optional-field](mix-record-with-an-optional-field.kav) | mix | positive | in a function that can fail (`fail`, `catch` with `return`), a missing answer kept in a `String?` field |
| [edges-mixed-script-question](edges-mixed-script-question.kav) | edges | positive | A question in Japanese and Cyrillic is printed as written |
| [edges-unicode-answer](edges-unicode-answer.kav) | edges | positive | An answer in Cyrillic comes back as typed |
| [edges-input-ends-after-two-lines](edges-input-ends-after-two-lines.kav) | edges | positive | Two prompts read two lines; the third meets the end of input |
| [misuse-answer-as-plain-text](misuse-answer-as-plain-text.kav) | misuse | negative | The answer is optional: it can't be kept as `String` without a default |
| [conformance: term-old-ask-names-are-errors](../../../conformance/14-standard-library/term-old-ask-names-are-errors.kav) | misuse | negative | `term.ask` is refused and names `term.prompt` |
| n/a | fails | | It never fails: the end of input gives `none` |
| [recipes-greet-a-new-user](recipes-greet-a-new-user.kav) | recipes | positive | A sign-up script answered through a pipe |
| [recipes-guess-the-number](recipes-guess-the-number.kav) | recipes | positive | A guessing game asked until the guess is right |
| [recipes-shopping-list-until-done](recipes-shopping-list-until-done.kav) | recipes | positive | Items asked for until the answer is `done` |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.prompt` | stages | positive | under `kavach test` `io.read_line` gives `none` at once, so no test waits for an answer |
