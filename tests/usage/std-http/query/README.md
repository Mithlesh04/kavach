# std.http.Request.query

`r.query: String` is a served request's text after `?`, as sent, and `""` when there is none; `r.path` is then the path alone. `GET /search?q=tea` reaches the handler with `r.path == "/search"` and `r.query == "q=tea"`. A request made by hand has `""` unless it is given. See [spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md).

The client sends a path's space percent-encoded and leaves out a `#fragment` (14.11, *What a URL may hold*), which the edges table relies on.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-empty-for-a-request-made-by-hand](basic-empty-for-a-request-made-by-hand.kav) | basic | positive | `""` by default |
| [serve: edges-query-apart-from-path](../serve/edges-query-apart-from-path.kav) | basic | positive | a served request's path and query, and a request with none |
| n/a | forms | | it is a field: one way to read it |
| n/a | layout | | made by the tool from the other cases |
| n/a | inputs | | it is a field: it takes nothing |
| n/a | types | | it is a `String`; a dict for it is a misuse case |
| n/a | nest | | shown in the recipe, inside a `for` |
| [chain-split-then-decode](chain-split-then-decode.kav) | chain | positive | `split` into pairs, then `percent_decode` each value |
| n/a | places | | every case reads it in a handler, the one place a served request is |
| n/a | mix | | the recipe uses it with `for`, `if` and `percent_decode` |
| [edges-what-the-server-takes-apart.cases.toml](edges-what-the-server-takes-apart.cases.toml) | edges | positive, 5 rows | an empty query, a fragment, a space, a second `?`, percent escapes |
| n/a | fails | | it is a field: reading it never fails |
| [misuse-a-dict-for-the-query](misuse-a-dict-for-the-query.kav) | misuse | negative | the text used as a dict of pairs |
| [recipes-a-search-handler](recipes-a-search-handler.kav) | recipes | positive | find `q`, decode it, 400 without it |
| [recipes-page-and-size](recipes-page-and-size.kav) | recipes | positive | page and size read from the query, with defaults |
| [recipes-sort-by-a-query-field](recipes-sort-by-a-query-field.kav) | recipes | positive | a list sorted by the query, 400 for an unknown field |
| n/a | stages | | no stage changes the result |
