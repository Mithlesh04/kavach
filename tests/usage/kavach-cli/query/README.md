# kavach-cli/query

`kavach query callers|uses|fails|type|find|tokens` ([13.2](../../../../docs/spec/13-ai-tooling/README.md), [13.9](../../../../docs/spec/13-ai-tooling/README.md)). The text form of an answer is an open question of chapter 13, and which names `tokens` lists isn't fixed, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 9 rows | each question, a variable's type at a line, a question about one file, and `tokens --format json` |
| [misuse-unknown-question](misuse-unknown-question.kav) | misuse | failure | kavach query asks callers, uses, fails, type, find or tokens; who is an argument it doesn't take, so it prints its usage with exit code 2. |
| n/a | edges | | a program with errors: the tool shows the errors instead, but the spec gives no exit code |
| [forms-kv-alias](forms-kv-alias.kav) | forms | positive | kv is a short alias for kavach, so kv query find answers the same and ends with exit code 0. |
| [chain-index-then-answer](chain-index-then-answer.kav) | chain | positive | The first query checks the project once and writes its index; the next one answers from it, and ends with exit code 0. |
| [inputs-file-outside-a-project](inputs-file-outside-a-project.kav) | inputs | positive | kavach query takes a file outside any project, which has no index and is checked on every call. |
| n/a | fails | | a program with errors gets no index and the errors are shown (13.9), but the spec gives no exit code |
| n/a | mix, recipes | | a mix or a recipe would read the answers, whose text form is an open question of chapter 13 |
| n/a | layout, types, nest, places | | a command line, not code: the shell splits its words, so it has no layout; it takes words, not typed values; it can't sit inside an expression; it runs from a shell, not from a place in code |
| n/a | stages | | `kavach query` is no stage: a case with `Command:` runs it instead of the stages (format.md) |
