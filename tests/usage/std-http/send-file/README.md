# std.http.send_file

`http.send_file(r, path) -> Response ! FsError` answers with the file at `path`, sent as `http.file` sends it, and adds an `etag` and a `last-modified`, so it answers `304` to a request that already holds this version. It needs `Fs.read` ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)). The cases write only files they remove, and never print a tag or a date, which come from the file's last change.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-file-with-its-version](basic-a-file-with-its-version.kav) | basic | positive | A file's text, with its `etag` and `last-modified` |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | The arguments by name, the function named by `use` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A path as a literal, a template, the request's own path, a call's result |
| [types-helpers-files.cases.toml](../types-helpers-files.cases.toml), row `send_file` | types | positive, 1 row | the `Response` and its fields, held in variables with their types written |
| [nest-helpers-files.cases.toml](../nest-helpers-files.cases.toml), row `send_file` | nest | positive, 1 row | inside another call |
| [chain-helpers-files.cases.toml](../chain-helpers-files.cases.toml), row `send_file` | chain | positive, 1 row | a header of its answer read on |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `send_file` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-files-in-a-lambda.cases.toml](../places-helpers-files-in-a-lambda.cases.toml), row `send_file` | places | positive, 1 row | in a lambda used as the handler |
| [mix-helpers-files.cases.toml](../mix-helpers-files.cases.toml), row `send_file` | mix | positive, 1 row | in a `for` loop, the result matched |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | An empty file, `HEAD`, the same date, another tag |
| [misuse-its-error-not-handled](misuse-its-error-not-handled.kav) | misuse | negative | The `FsError` not handled |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 2 rows | A missing file: `NotFound`; a folder: `IsFolder` |
| [recipes-a-download-kept-by-the-client](recipes-a-download-kept-by-the-client.kav) | recipes | positive | 304 while the file stays the same, 200 once it changed |
| [stages-helpers-test-needs-uses.cases.toml](../stages-helpers-test-needs-uses.cases.toml), row `send_file` | stages | negative, 1 row | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
