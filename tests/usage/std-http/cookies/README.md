# std.http.cookies

`http.cookies(r) -> {String: String}` gives the cookies a request sent, by name: the `name=value` pairs of every `cookie` header, split at `;`, with the spaces around them and a value's surrounding `"` left out. A pair with no `=` or a name that isn't a token is skipped, and a name sent twice keeps its first value. It needs no capability ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-cookies](basic-two-cookies.kav) | basic | positive | A `cookie` header of two pairs |
| [forms-more-named-arguments.cases.toml](../forms-more-named-arguments.cases.toml), row `cookies` | forms | positive, 1 row | every argument by name |
| [forms-more-named-by-use.cases.toml](../forms-more-named-by-use.cases.toml), row `cookies` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | No `cookie` header, one, two, a header's name in capitals |
| [types-more.cases.toml](../types-more.cases.toml), row `cookies` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-more.cases.toml](../nest-more.cases.toml), row `cookies` | nest | positive, 1 row | inside another call or expression |
| [chain-more.cases.toml](../chain-more.cases.toml), row `cookies` | chain | positive, 1 row | its result feeds the next call |
| [places-more-in-a-test-block.cases.toml](../places-more-in-a-test-block.cases.toml), row `cookies` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-more-in-a-lambda.cases.toml](../places-more-in-a-lambda.cases.toml), row `cookies` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [mix-more.cases.toml](../mix-more.cases.toml), row `a-session-opened-with-if-let` | mix | positive, 1 row | with loops, `match`, records, tasks and dicts, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | No value, quotes, spaces, no `=`, an empty name, a name with a space, a name twice, an escape kept |
| [misuse-more.cases.toml](../misuse-more.cases.toml), row `cookies` | misuse | negative, 1 row | refused when compiling |
| [recipes-a-page-in-the-visitors-language](recipes-a-page-in-the-visitors-language.kav) | recipes | positive | A greeting chosen by a cookie, with a default |
| n/a | fails | | it can't fail: a pair it can't read is skipped |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
