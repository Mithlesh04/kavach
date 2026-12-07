# std.term.confirm

`term.confirm(question: String, default: Bool) -> Bool` asks a yes-or-no question, shown with `[y/N]`, or `[Y/n]` when `default` is `true` ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). `y` or `yes` gives `true`, `n` or `no` gives `false`; anything else, an empty line or the end of input gives `default`. A case without `Stdin:` reads an empty standard input, so the question meets the end of input at once; a case with `Stdin:` gives the answers. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-keep-a-file](basic-keep-a-file.kav) | basic | positive | An `if` on the answer keeps the file at the end of input |
| [inputs-default-from-a-variable](inputs-default-from-a-variable.kav) | inputs | positive | `default` from a variable, the question from a template |
| [nest-inside-not](nest-inside-not.kav) | nest | positive | The answer inside `not` |
| n/a | chain | | It gives a `Bool`, which has no methods to chain (14.2) |
| [edges-every-answer](edges-every-answer.kav) | edges | positive | `y`, `yes`, `n`, `no` and an unclear answer |
| [misuse-no-default](misuse-no-default.kav) | misuse | negative | `default` must be given |
| [recipes-ask-before-deleting](recipes-ask-before-deleting.kav) | recipes | positive | Temporary files deleted after a `yes` |
| [conformance: term-confirm-gives-its-default-at-the-end-of-input](../../../conformance/14-standard-library/term-confirm-gives-its-default-at-the-end-of-input.kav) | edges | positive | Both defaults, and how each is shown |
| not written | edges | | `Y`, `YES` or ` y `: the spec doesn't say whether case and spaces count (open question) |
| n/a | forms, types | | One form; it takes text and a `Bool` and gives a `Bool` |
| n/a | places, mix | | Covered by the `recipes` and `edges` cases |
| n/a | fails | | It never fails: the end of input gives `default` |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.confirm` | stages | positive | under `kavach test` `io.read_line` gives `none` at once, so no test waits for an answer |
