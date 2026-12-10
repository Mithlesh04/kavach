# std.http.percent_encode

`http.percent_encode(text) -> String` gives `text` ready for a URL's path segment or query value: every byte of its UTF-8 but RFC 3986's unreserved characters (ASCII letters, digits, `-`, `.`, `_`, `~`) becomes `%XX`, in capitals. It needs no capability ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-encode-a-search-word](basic-encode-a-search-word.kav) | basic | positive | A space becomes `%20` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A literal, a call's result, a list item, joined text |
| [nest-in-a-url](nest-in-a-url.kav) | nest | positive | Inside the text that builds a URL |
| [chain-encode-then-decode](chain-encode-then-decode.kav) | chain | positive | Encoded, decoded, the same |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | Empty, `/?=`, `%`, three-byte characters, `@:`, only unreserved |
| [misuse-number-for-text](misuse-number-for-text.kav) | misuse | negative | A number where text goes |
| [recipes-build-a-search-url](recipes-build-a-search-url.kav) | recipes | positive | A query built from names and values |
| [recipes-a-query-string-from-pairs](recipes-a-query-string-from-pairs.kav) | recipes | positive | A query string from pairs, `&` and `/` in values encoded |
| [recipes-a-signed-download-link](recipes-a-signed-download-link.kav) | recipes | positive | A link with an expiry and an HMAC; a changed expiry fails |
| [conformance: http-percent-encode-keeps-only-unreserved-characters](../../../conformance/14-standard-library/http-percent-encode-keeps-only-unreserved-characters.kav) | edges | positive | Covered by conformance: every unreserved character |
| n/a | fails | | `percent_encode` can't fail: every text has an encoding |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `percent_encode` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `percent_encode` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-module-constant.cases.toml](../places-in-a-module-constant.cases.toml), row `percent_encode` | places | positive, 1 row | working out a module constant before `main` |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `percent_encode` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `percent_encode` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 8 rows | a record's method, a lambda over a local, `if let`, a `match` guard, a module constant's dict, a frozen list, tasks waited in order, a union's payload |
| n/a | types | | it takes a `String` and gives a `String`; no other type goes in or out, and it has no type parameter |
