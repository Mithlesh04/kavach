# std.http.text

`http.text(status, body) -> Response` makes a response with the `Int` status and the `String` body as UTF-8 bytes. It needs no capability: it only builds a value ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ok-text](basic-ok-text.kav) | basic | positive | A 200 with text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | Literals, a list item and a call, computed values |
| [nest-status-in-print](nest-status-in-print.kav) | nest | positive | The status read inside a comparison |
| [chain-body-to-lines](chain-body-to-lines.kav) | chain | positive | Body back to text, then lines |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty, past ASCII, one letter, long |
| [misuse-status-as-text](misuse-status-as-text.kav) | misuse | negative | Text where the status goes |
| [recipes-a-not-found-page](recipes-a-not-found-page.kav) | recipes | positive | 200 for the home page, a 404 that names any other path |
| [recipes-a-health-and-version-endpoint](recipes-a-health-and-version-endpoint.kav) | recipes | positive | Health and version endpoints checked before a deploy |
| [recipes-a-csv-report](recipes-a-csv-report.kav) | recipes | positive | A CSV report built with map and join |
| n/a | fails | | `text` can't fail: it builds a value |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `text` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `text` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `text` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-in-a-handler-match-arm.cases.toml](../places-in-a-handler-match-arm.cases.toml), row `text` | places | positive, 1 row | in a `match` arm of a handler |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `text` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 6 rows | a record's method, a generic function with a bound, a union in `match` arms, `if` as the last value, `match` guards, handlers in tasks |
| n/a | types | | it takes an `Int` status and a `String` body and gives a `Response`; no other type goes in, and it has no type parameter |
