# std.http.post_multipart

`http.post_multipart(url, fields: [FormField]) -> Response ! HttpError` posts a `multipart/form-data` form, as the web's `FormData` does. A `FormField(name:, value:, filename:, content_type:, stream:)` is a plain field, or a file when it has a `filename`; its data is `value`, then each piece of `stream`, so a file given as `fs.chunks(path, 65_536)` is read from disk as it is sent. It goes over HTTP/1.1, in chunks, and needs `Net` ([spec 14.11.3](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-field-and-a-file](basic-a-field-and-a-file.kav) | basic | positive | A title and a file, read part by part |
| [forms-helpers-network-named-arguments.cases.toml](../forms-helpers-network-named-arguments.cases.toml), row `post_multipart` | forms | positive, 1 row | every argument by name; `post_form` and `post_multipart` are `Known-bug`: the code names `url` `target` |
| [forms-helpers-network-named-by-use.cases.toml](../forms-helpers-network-named-by-use.cases.toml), row `post_multipart` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | Data in `value`, in a `stream`, in both; a type given and left out; an empty file |
| [types-helpers-network.cases.toml](../types-helpers-network.cases.toml), row `post_multipart` | types | positive, 1 row | what goes in and what comes out, held in variables with their types written |
| [nest-helpers-network.cases.toml](../nest-helpers-network.cases.toml), row `post_multipart` | nest | positive, 1 row | inside another call or expression |
| [chain-helpers-network.cases.toml](../chain-helpers-network.cases.toml), row `post_multipart` | chain | positive, 1 row | its result feeds the next call |
| [places-helpers-network-in-a-test-block.cases.toml](../places-helpers-network-in-a-test-block.cases.toml), row `post_multipart` | places | positive, 1 row | in a `test` block with `uses Net`, against a server of the same test |
| [places-helpers-in-a-spawned-task.cases.toml](../places-helpers-in-a-spawned-task.cases.toml), row `post_multipart` | places | positive, 1 row | in a task of its own, its result from `wait` |
| [mix-helpers-network.cases.toml](../mix-helpers-network.cases.toml), row `fields-mapped-from-a-dict` | mix | positive, 1 row | with loops, `match`, tasks and `Shared`, as each row says |
| [edges-quotes-and-line-ends-in-names](edges-quotes-and-line-ends-in-names.kav) | edges | positive | `%22`, `%0D` and `%0A` in the body the server got |
| [edges-a-value-that-looks-like-a-boundary](edges-a-value-that-looks-like-a-boundary.kav) | edges | positive | Text with `--` lines of its own, whole |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `post_multipart` | misuse | negative, 1 row | refused when compiling |
| [fails-helpers-bad-urls.cases.toml](../fails-helpers-bad-urls.cases.toml), row `post_multipart` | fails | failure, 1 row | a user and password, port 0, another scheme: `BadUrl` |
| [fails-helpers-nobody-answers.cases.toml](../fails-helpers-nobody-answers.cases.toml), row `post_multipart` | fails | failure, 1 row | a server that has stopped: `Network` |
| [fails-lines-in-other-text.cases.toml](../fails-lines-in-other-text.cases.toml), rows `content-type-…` and `the-second-fields-type` | fails | failure, 4 rows | a CR, LF or NUL in a field's `content_type`: `BadMessage`, with nothing sent |
| [recipes-upload-a-file-from-disk](recipes-upload-a-file-from-disk.kav) | recipes | positive | `fs.chunks` as the stream, the bytes counted a piece at a time |
| [recipes-a-report-with-its-table](recipes-a-report-with-its-table.kav) | recipes | positive | A CSV built in memory, sent as a file beside a plain field |
| [stages-helpers-test-needs-uses.cases.toml](../stages-helpers-test-needs-uses.cases.toml), row `post_multipart` | stages | negative, 1 row | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
