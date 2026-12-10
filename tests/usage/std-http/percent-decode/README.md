# std.http.percent_decode

`http.percent_decode(text) -> String ! HttpError` gives `text` with each `%XX` turned back into its byte, hex digits in capitals or not. A `+` stays a `+`. A `%` without two hexadecimal digits after it, or bytes that aren't UTF-8, fail with `BadUrl(url: text)`. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-decode-a-query-value](basic-decode-a-query-value.kav) | basic | positive | `%20` becomes a space |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | Capital and small hex, a call's result, joined text |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | Inside an `if`, with `catch` |
| [chain-decode-then-split](chain-decode-then-split.kav) | chain | positive | Decoded, split, counted |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | Empty, `+`, no escapes, `%25`, three-byte characters, text not encoded |
| [misuse-result-without-try](misuse-result-without-try.kav) | misuse | negative | The result used without `try` |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 5 rows | Lone `%`, one digit, not hex, cut UTF-8 |
| [recipes-read-a-query-string](recipes-read-a-query-string.kav) | recipes | positive | Each value of a query string decoded |
| [conformance: http-percent-decode-refuses-a-bad-escape](../../../conformance/14-standard-library/http-percent-decode-refuses-a-bad-escape.kav) | fails | failure | Covered by conformance: `100%`, `%4`, `%G1`, `%FF` |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
