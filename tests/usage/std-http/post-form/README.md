# std.http.post_form

`http.post_form(url, fields: [Param]) -> Response ! HttpError` posts a plain form: `content-type: application/x-www-form-urlencoded`, its body `http.query_text(fields)`. The response is held to the default `FetchLimits`. It needs `Net` ([spec 14.11.3](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)). Every case posts to a server the same program starts.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-send-a-form](basic-send-a-form.kav) | basic | positive | Two fields posted, and what the server got |
| [forms-helpers-network-named-arguments.cases.toml](../forms-helpers-network-named-arguments.cases.toml), row `post_form` | forms | positive, 1 row | every argument by name; `post_form` and `post_multipart` are `Known-bug`: the code names `url` `target` |
| [forms-helpers-network-named-by-use.cases.toml](../forms-helpers-network-named-by-use.cases.toml), row `post_form` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | Fields as a variable, a call's result, a mapped list; a URL joined from parts |
| [types-helpers-network.cases.toml](../types-helpers-network.cases.toml), row `post_form` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers-network.cases.toml](../nest-helpers-network.cases.toml), row `post_form` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers-network.cases.toml](../chain-helpers-network.cases.toml), row `post_form` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-network-in-a-test-block.cases.toml](../places-helpers-network-in-a-test-block.cases.toml), row `post_form` | places | positive, 1 row | in a `test` block with `uses Net`, against a server of the same test |
| [places-helpers-in-a-spawned-task.cases.toml](../places-helpers-in-a-spawned-task.cases.toml), row `post_form` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [mix-helpers-network.cases.toml](../mix-helpers-network.cases.toml), row `a-form-for-each-item` | mix | positive, 1 row | with loops, `match`, tasks and `Shared`, as each row says |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | No fields, separators in a name and a value, an empty value, a name twice, three-byte characters |
| [edges-a-refusal-is-a-response](edges-a-refusal-is-a-response.kav) | edges | positive | A 422 comes back as a response |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `post_form` | misuse | negative, 1 row | refused when compiling |
| [fails-helpers-bad-urls.cases.toml](../fails-helpers-bad-urls.cases.toml), row `post_form` | fails | failure, 1 row | a user and password, port 0, another scheme: `BadUrl` |
| [fails-helpers-nobody-answers.cases.toml](../fails-helpers-nobody-answers.cases.toml), row `post_form` | fails | failure, 1 row | a server that has stopped: `Network` |
| [recipes-a-guest-book](recipes-a-guest-book.kav) | recipes | positive | A form read by the server, entries kept in a `Shared` list, 400 without a name |
| [stages-helpers-test-needs-uses.cases.toml](../stages-helpers-test-needs-uses.cases.toml), row `post_form` | stages | negative, 1 row | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
