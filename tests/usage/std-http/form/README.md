# std.http.form

`http.form(r) -> Form ! HttpError` opens a `multipart/form-data` body, from `r.body` or `r.read_body()` alike, to read a part at a time: `form.next()` gives each `FormPart` (`name`, `filename`, `content_type`), whose data is read with `part.read()` or `part.text()`. A form that isn't `multipart/form-data`, has no boundary, or is cut off fails with `BadMessage` ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/03-forms-and-urls.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-two-fields](basic-read-two-fields.kav) | basic | positive | Two text fields from a hand-made request |
| [chain-part-text-upper](chain-part-text-upper.kav) | chain | positive | The first part's text, upper case |
| [edges-file-part-defaults](edges-file-part-defaults.kav) | edges | positive | No file name for a field; `text/plain` when no type is given |
| [misuse-form-without-try](misuse-form-without-try.kav) | misuse | negative | The form used without `try` |
| [fails-not-a-form](fails-not-a-form.kav) | fails | failure | Plain text, no boundary, cut off |
| [recipes-count-an-uploads-bytes](recipes-count-an-uploads-bytes.kav) | recipes | positive | Plain fields printed, a file's bytes counted a piece at a time |
| [recipes-a-signup-form-into-a-record](recipes-a-signup-form-into-a-record.kav) | recipes | positive | Plain fields into a record with a default, written as JSON |
| [recipes-list-the-uploaded-files](recipes-list-the-uploaded-files.kav) | recipes | positive | Each uploaded file listed with its type and size |
| [conformance: http-forms-read-part-by-part](../../../conformance/14-standard-library/http-forms-read-part-by-part.kav) | inputs | positive | Covered by conformance: a body read whole or with `read_body`, parts skipped |
| n/a | nest | | `form` gives a reader that is stepped through, not a value to use inside an expression; [chain-part-text-upper](chain-part-text-upper.kav) calls `next()` on it in place |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what the call means |
| [forms-named-arguments.cases.toml](../forms-named-arguments.cases.toml), row `form` | forms | positive, 1 row | every argument by name |
| [forms-named-by-use.cases.toml](../forms-named-by-use.cases.toml), row `form` | forms | positive, 1 row | named alone after `use std.http.{…}` brings it in |
| [places-in-a-test-block.cases.toml](../places-in-a-test-block.cases.toml), row `form` | places | positive, 1 row | in a `test` block, checked with `assert` |
| [places-in-a-handler-match-arm.cases.toml](../places-in-a-handler-match-arm.cases.toml), row `form` | places | positive, 1 row | in a `match` arm of a handler |
| [mix-pure-in-a-loop-with-match.cases.toml](../mix-pure-in-a-loop-with-match.cases.toml), row `form` | mix | positive, 1 row | in a loop over a few inputs, with a `match` on the result |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 4 rows | fields into a dict, `BadMessage` matched in a `catch`, a record with defaults, file names matched with a guard |
| [types-the-part-fields](types-the-part-fields.kav) | types | positive | a part's `String` name, `String?` file name, `String` content type, `Bytes?` pieces |
