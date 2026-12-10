# std.term.prompt_secret

`term.prompt_secret(question: String) -> Secret?` asks for a password or a token without showing the typing (`io.read_hidden`), and gives `Secret(text: …)`, or `none` at the end of input ([spec 14.13](../../../../docs/spec/14-standard-library/13-term.md#prompts)). When standard input is not a terminal, `io.read_hidden` reads an ordinary line (14.6), so a pipe can answer it. `Secret`'s `text` is a `secret` field (8.7): it prints as `<secret>`, and only `reveal` makes what is made from it plain. A case without `Stdin:` reads an empty standard input, so the prompt meets the end of input at once; a case with `Stdin:` gives the answer. It needs `Console`, a default capability.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-token-prints-hidden](basic-token-prints-hidden.kav) | basic | positive | A token, or a default `Secret`, prints with its text hidden |
| [conformance: term-a-secret-prints-hidden](../../../conformance/14-standard-library/term-a-secret-prints-hidden.kav) | basic | positive | A `Secret` prints as `Secret(text: <secret>)` |
| n/a | forms, types | | One form; it takes text and gives `Secret?` |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [inputs-question-in-a-variable](inputs-question-in-a-variable.kav) | inputs | positive | The question kept in a variable |
| [nest-inside-a-record](nest-inside-a-record.kav) | nest | positive | The secret fills a field of a record |
| [chain-reveal-the-length](chain-reveal-the-length.kav) | chain | positive | `.text`, `len()`, then `reveal` of the length |
| n/a | places | | Covered by the `recipes` case |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 3 rows | in `if let`, and a `match` with a guard on the length `reveal` gives |
| [mix-pass-to-a-secret-parameter](mix-pass-to-a-secret-parameter.kav) | mix | positive | passed to a `secret` parameter of a function that can fail, in a `for` loop |
| [edges-token-typed](edges-token-typed.kav) | edges | positive | A token typed through a pipe is kept as a `Secret` |
| [misuse-secret-as-text](misuse-secret-as-text.kav) | misuse | negative | A `Secret` is not a `String` |
| [conformance: term-secrets-cant-be-printed](../../../conformance/14-standard-library/term-secrets-cant-be-printed.kav) | misuse | negative | Printing `.text` is refused |
| n/a | fails | | It never fails: the end of input gives `none` |
| [recipes-check-a-pin](recipes-check-a-pin.kav) | recipes | positive | A PIN typed is compared with the stored one |
| [recipes-connect-with-an-api-token](recipes-connect-with-an-api-token.kav) | recipes | positive | The spec's example: the token's `text` goes to `connect`'s `secret` parameter |
| [recipes-retry-until-it-looks-like-a-key](recipes-retry-until-it-looks-like-a-key.kav) | recipes | positive | A token asked again until it looks like a key, never printed |
| [stages-no-answer-under-test.cases.toml](../stages-no-answer-under-test.cases.toml), row `std.term.prompt_secret` | stages | positive | under `kavach test` `io.read_hidden` gives `none`, so it does too (14.6) |
