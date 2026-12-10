# std.http.file

`http.file(path) -> Response ! FsError` answers with a file, sent as it is read, never held in memory whole: its `content-type` comes from the file's extension and its `content-length` from its size. It needs `Fs.read` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)). The cases write only inside a folder they make and remove.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-serve-a-file](basic-serve-a-file.kav) | basic | positive | A file's text and `content-length` |
| [edges-an-empty-file](edges-an-empty-file.kav) | edges | positive | `content-length: 0`, no body |
| [misuse-result-without-catch](misuse-result-without-catch.kav) | misuse | negative | The `FsError` not handled |
| [fails-a-missing-file](fails-a-missing-file.kav) | fails | failure | `NotFound` naming the path |
| [recipes-serve-a-folder-of-pages](recipes-serve-a-folder-of-pages.kav) | recipes | positive | A folder's pages served by path, `..` refused, 404 for a missing one |
| [recipes-a-download-checked-against-the-disk](recipes-a-download-checked-against-the-disk.kav) | recipes | positive | A download checked against the file by SHA-256 |
| [recipes-ask-the-size-before-downloading](recipes-ask-the-size-before-downloading.kav) | recipes | positive | `HEAD` for the size first, only small files downloaded |
| [conformance: http-file-needs-fs-read](../../../conformance/14-standard-library/http-file-needs-fs-read.kav) | misuse | negative | Covered by conformance: `file` without `Fs.read` |
| [conformance: http-head-sends-headers-only](../../../conformance/14-standard-library/http-head-sends-headers-only.kav) | edges | positive | Covered by conformance: `HEAD` of a file |
| n/a | inputs, nest, chain | | It takes one path and gives a `Response` a handler returns |
| not written | edges | | The `content-type` for each extension: the spec doesn't list them |
| [stages-test-needs-uses.cases.toml](../stages-test-needs-uses.cases.toml), row `std.http.file` | stages | negative | `main` has every capability; a `test` block without `uses` is refused at check |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | the path by name, the function named by `use` |
| [types-the-file-field](types-the-file-field.kav) | types | positive | `file` is a `String?`: set by `http.file`, `none` for `http.text` |
| [places-in-a-match-arm-of-a-handler](places-in-a-match-arm-of-a-handler.kav) | places | positive | in a `match` arm of a handler |
| [mix-a-shared-count-of-downloads](mix-a-shared-count-of-downloads.kav) | mix | positive | a lambda handler counts downloads in a `Shared` value |
