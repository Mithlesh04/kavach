# std.http.from_dir

`http.from_dir(r, root, strip: String = "") -> Response` answers with the file under the folder `root` that `r.path` names, `strip` taken off its start first. Nothing outside `root` is ever sent, nor a file whose name starts with `.`; a folder sends its `index.html`. It needs `Fs.read` ([spec 14.11.8](../../../../docs/spec/14-standard-library/11-http/08-serving.md)). The cases write only inside a folder they make and remove.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-small-site](basic-a-small-site.kav) | basic | positive | The index page, a file, a missing one |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | `strip` by name, by position, left out; every argument by name; named by `use` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A root as a literal, a constant, a template, a folder further in |
| [types-helpers-files.cases.toml](../types-helpers-files.cases.toml), row `from_dir` | types | positive, 1 row | the `Response` and its fields, held in variables with their types written |
| [nest-helpers-files.cases.toml](../nest-helpers-files.cases.toml), row `from_dir` | nest | positive, 1 row | inside another call |
| [chain-helpers-files.cases.toml](../chain-helpers-files.cases.toml), row `from_dir` | chain | positive, 1 row | a header of its answer read on |
| [places-helpers-in-a-test-block.cases.toml](../places-helpers-in-a-test-block.cases.toml), row `from_dir` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-helpers-files-in-a-lambda.cases.toml](../places-helpers-files-in-a-lambda.cases.toml), row `from_dir` | places | positive, 1 row | in a lambda used as the handler |
| [mix-helpers-files.cases.toml](../mix-helpers-files.cases.toml), row `from_dir` | mix | positive, 1 row | in a `for` loop, the result matched |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 12 rows | `HEAD`, other methods, hidden files, `..` encoded, a folder with no index page, a space, a path outside `strip` |
| [misuse-helpers.cases.toml](../misuse-helpers.cases.toml), row `from_dir` | misuse | negative, 1 row | refused when compiling |
| [recipes-a-site-with-an-api-beside-it](recipes-a-site-with-an-api-beside-it.kav) | recipes | positive | Files under `/static`, JSON under `/api`, 404 for the rest |
| [recipes-files-a-browser-keeps](recipes-files-a-browser-keeps.kav) | recipes | positive | The second request with the file's `etag`: 304 |
| [stages-helpers-test-needs-uses.cases.toml](../stages-helpers-test-needs-uses.cases.toml), row `from_dir` | stages | negative, 1 row | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | fails | | it can't fail: a file it can't send is a 404 answer, in the edges cases |
| [conformance: http-from-dir-never-leaves-its-folder](../../../conformance/14-standard-library/http-from-dir-never-leaves-its-folder.kav) | edges | conformance | every way out of the folder, as sent over a real connection, `301` for a folder without its `/` |
| not written | edges | | A link inside `root`: making one needs a right that Windows doesn't give every user |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
