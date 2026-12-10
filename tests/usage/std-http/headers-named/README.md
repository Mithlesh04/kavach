# std.http.Request.headers_named

`r.headers_named(name) -> [String]` gives the values of every header named `name`, the name in any case, in the order they came. Headers are a list, and a name may come more than once: two `cookie` lines stay two values, never one. `r.header(name)` gives the first alone. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md) and [decision 0087](../../../../docs/decisions/0087-http-headers-and-server-limits.md).

Most cases make a `Request` by hand, as a test of a handler does, so they need no network; the places case reads one `http.serve` received. A request made by hand has its header names in lower case, as a served one has them.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-cookie](basic-every-cookie.kav) | basic | positive | two `cookie` headers, in order |
| n/a | forms | | one way to call it |
| n/a | layout | | made by the tool from the other cases |
| [inputs-the-name-in-any-case.cases.toml](inputs-the-name-in-any-case.cases.toml) | inputs | positive, 3 rows | the name asked in lower case, title case and capitals |
| n/a | types | | it takes a `String` and gives `[String]`; one `String` for it is a misuse case |
| [nest-a-count-in-a-condition](nest-a-count-in-a-condition.kav) | nest | positive | `len()` inside an `if` |
| [chain-join-the-values](chain-join-the-values.kav) | chain | positive | `join` into one line |
| [places-a-handler-of-http-serve](places-a-handler-of-http-serve.kav) | places | positive | in a handler, the headers `http.request` sent |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 5 rows | a `for` loop with `match` guards, a lambda over a parameter, a field that may be left out, a tuple taken apart, tasks waited in order |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | no headers, no such name, an empty value, a value with commas, a longer name |
| [conformance: http-headers-keep-repeats](../../../conformance/14-standard-library/http-headers-keep-repeats.kav) | edges | conformance | repeats kept on a request and a response |
| n/a | fails | | it never fails: it gives `[]` for a name no header has |
| [misuse-a-list-for-one-value](misuse-a-list-for-one-value.kav) | misuse | negative | the list used as one `String` |
| [recipes-the-first-hop-of-forwarded-for](recipes-the-first-hop-of-forwarded-for.kav) | recipes | positive | the client behind proxies |
| [recipes-read-every-cookie](recipes-read-every-cookie.kav) | recipes | positive | every cookie line split into a dict |
| [recipes-merge-feature-flags](recipes-merge-feature-flags.kav) | recipes | positive | flags from several headers trimmed and kept once each |
| n/a | stages | | no stage changes the result |
