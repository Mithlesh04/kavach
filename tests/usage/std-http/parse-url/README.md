# std.http.parse_url

`http.parse_url(text) -> Url ! HttpError` splits a URL as the web's `URL` does, and `url.text()` puts one together again. A `Url` holds the `scheme`, the `host` as written, the `port` (the scheme's own when left out), the `path` and `fragment` as sent, and the `query` as decoded `Param`s. It takes `http://`, `https://`, `ws://` and `wss://` URLs by the rules of a request's URL, and fails with `BadUrl` as a request would. It needs no capability ([spec 14.11.3](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-parts-of-a-url](basic-the-parts-of-a-url.kav) | basic | positive | Each part of one URL |
| [forms-helpers-named-arguments.cases.toml](../forms-helpers-named-arguments.cases.toml), row `parse_url` | forms | positive, 1 row | every argument by name |
| [forms-helpers-named-by-use.cases.toml](../forms-helpers-named-by-use.cases.toml), row `parse_url` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A literal, a variable, text joined, a template, a request's header |
| [types-helpers.cases.toml](../types-helpers.cases.toml), row `parse_url` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers.cases.toml](../nest-helpers.cases.toml), row `parse_url` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers.cases.toml](../chain-helpers.cases.toml), row `parse_url` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `parse_url` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-in-a-lambda.cases.toml](../places-helpers-in-a-lambda.cases.toml), row `parse_url` | places | positive, 1 row | inside a lambda that `map` runs on each item |
| [places-helpers-in-a-module-constant.cases.toml](../places-helpers-in-a-module-constant.cases.toml), row `parse_url` | places | positive, 1 row | working out a module constant before `main` |
| [mix-helpers.cases.toml](../mix-helpers.cases.toml), row `a-url-as-a-union` | mix | positive, 1 row | with loops, `match`, records, unions and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 11 rows | Each scheme's own port, ports 1 and 65535, an IPv6 host, no path, a space, an empty query |
| [edges-text-again.cases.toml](edges-text-again.cases.toml) | edges | positive, 6 rows | `url.text()`: the scheme's own port left out, another one kept, the query encoded |
| [edges-the-longest-host](edges-the-longest-host.kav) | edges | positive | A host of 253 characters, and one of 254 |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `parse_url` | misuse | negative, 1 row | refused when compiling |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 11 rows | No scheme, a path alone, ports out of range or empty, a host past ASCII, a line end, a bad escape: `BadUrl` |
| [fails-helpers-bad-urls.cases.toml](../fails-helpers-bad-urls.cases.toml), row `parse_url` | fails | failure, 1 row | a user and password, port 0, another scheme: `BadUrl` |
| [recipes-redirect-only-to-our-own-pages](recipes-redirect-only-to-our-own-pages.kav) | recipes | positive | A `next` address followed only on the site's own host |
| [recipes-drop-tracking-from-a-link](recipes-drop-tracking-from-a-link.kav) | recipes | positive | `utm_…` fields left out of a link, with `with` |
| n/a | stages | | no capability, and a bad URL written in the code is an error value, not a contract: it compiles and fails when the call runs (14.11.3) |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
