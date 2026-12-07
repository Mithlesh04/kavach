# kavach-cli/query

`kavach query callers|uses|fails|type|find|tokens` ([13.2](../../../../docs/spec/13-ai-tooling.md), [13.9](../../../../docs/spec/13-ai-tooling.md)). The text form of an answer is an open question of chapter 13, and which names `tokens` lists isn't fixed, so cases check the exit code.

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](basic.cases.toml) | basic | positive, 9 rows | each question, a variable's type at a line, a question about one file, and `tokens --format json` |
| [misuse-unknown-question](misuse-unknown-question.kav) | misuse | failure | kavach query asks callers, uses, fails, type, find or tokens; who is an argument it doesn't take, so it prints its usage with exit code 2. |
| n/a | edges | | a program with errors: the tool shows the errors instead, but the spec gives no exit code |
