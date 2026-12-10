# std.uuid.parse

`uuid.parse(text) -> Uuid ! UuidError`: the UUID `text` writes. It reads exactly 36 characters, hexadecimal digits in groups of 8, 4, 4, 4 and 12 with a `-` between them, in upper or lower case, of any version and variant. Anything else fails with `Invalid(text)`. Spec [14.36](../../../../docs/spec/14-standard-library/36-uuid.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-read-and-print](basic-read-and-print.kav) | basic | positive | read, then printed |
| [forms-named-text](forms-named-text.kav) | forms | positive | `text:` by name |
| n/a | layout | | made by the tool from other cases |
| [inputs-a-variable-and-a-template](inputs-a-variable-and-a-template.kav) | inputs | positive | a variable, a template |
| [types-an-error-passed-on](types-an-error-passed-on.kav) | types | positive, failure | `uuid.UuidError` passed on with `try` |
| [nest-in-a-catch-default](nest-in-a-catch-default.kav) | nest | positive | `catch` gives the nil UUID inside `print` |
| [chain-parse-then-display](chain-parse-then-display.kav) | chain | positive | upper case in, lower case out |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | positive | inside `map`'s lambda |
| [mix-match-ok-and-err](mix-match-ok-and-err.kav) | mix | positive, failure | `match` with `ok` and `err` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | nil, max, mixed case, digits only, versions 1, 6 and 8 |
| [misuse-without-try](misuse-without-try.kav) | misuse | negative | the error not handled |
| [misuse-a-number](misuse-a-number.kav) | misuse | negative | an `Int` for the text |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 8 rows | short, long, `urn:uuid:`, `_`, a space, `G`, another script's digit, a dash moved |
| [recipes-an-id-from-a-url-path](recipes-an-id-from-a-url-path.kav) | recipes | positive, failure | the id at the end of a URL path |
| [recipes-ids-from-a-csv-column](recipes-ids-from-a-csv-column.kav) | recipes | positive | ids read from a CSV column |
| [recipes-a-transfer-from-request-fields](recipes-a-transfer-from-request-fields.kav) | recipes | positive | two ids read from request fields |
| n/a | stages | | `parse` fails with an error value, never a contract, so text known while compiling fails while running, as text read then does |

Reading in either case and writing back: conformance [uuids-read-and-write-their-text](../../../conformance/14-standard-library/uuids-read-and-write-their-text.kav). Braces, missing dashes, `g`, a leading space and empty text: [uuids-refuse-anything-else](../../../conformance/14-standard-library/uuids-refuse-anything-else.kav).
