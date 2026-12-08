# std.term.prompt_secret

`term.prompt_secret(question: String) -> Secret?` asks for a password or a token without showing the typing (`io.read_hidden`), and gives `Secret(text: …)`, or `none` at the end of input ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). When standard input is not a terminal, `io.read_hidden` reads an ordinary line (14.6), so a pipe can answer it. `Secret`'s `text` is a `secret` field (8.7): it prints as `<secret>`, and only `reveal` makes what is made from it plain. A case without `Stdin:` reads an empty standard input, so the prompt meets the end of input at once; a case with `Stdin:` gives the answer. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-token-prints-hidden](basic-token-prints-hidden.kav) | basic | positive | A token, or a default `Secret`, prints with its text hidden |
| [inputs-question-in-a-variable](inputs-question-in-a-variable.kav) | inputs | positive | The question kept in a variable |
| [nest-inside-a-record](nest-inside-a-record.kav) | nest | positive | The secret fills a field of a record |
| [chain-reveal-the-length](chain-reveal-the-length.kav) | chain | positive | `.text`, `len()`, then `reveal` of the length |
| [edges-token-typed](edges-token-typed.kav) | edges | positive | A token typed through a pipe is kept as a `Secret` |
| [misuse-secret-as-text](misuse-secret-as-text.kav) | misuse | negative | A `Secret` is not a `String` |
| [recipes-check-a-pin](recipes-check-a-pin.kav) | recipes | positive | A PIN typed is compared with the stored one |
| [conformance: term-secrets-cant-be-printed](../../../conformance/14-standard-library/term-secrets-cant-be-printed.kav) | misuse | negative | Printing `.text` is refused |
| [conformance: term-a-secret-prints-hidden](../../../conformance/14-standard-library/term-a-secret-prints-hidden.kav) | basic | positive | A `Secret` prints as `Secret(text: <secret>)` |
| n/a | forms, types | | One form; it takes text and gives `Secret?` |
| n/a | places, mix | | Covered by the `recipes` case |
| n/a | fails | | It never fails: the end of input gives `none` |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.prompt_secret` | stages | positive | under `kavach test` `io.read_hidden` gives `none`, so it does too (14.6) |
