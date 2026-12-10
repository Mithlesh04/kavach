# std.http.text

`http.text(status, body) -> Response` makes a response with the `Int` status and the `String` body as UTF-8 bytes. It needs no capability: it only builds a value ([spec 14.11](../../../../docs/spec/14-standard-library/11-http/README.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-ok-text](basic-ok-text.kav) | basic | positive | A 200 with text |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 3 rows | Literals, a list item and a call, computed values |
| [nest-status-in-print](nest-status-in-print.kav) | nest | positive | The status read inside a comparison |
| [chain-body-to-lines](chain-body-to-lines.kav) | chain | positive | Body back to text, then lines |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | Empty, past ASCII, one letter, long |
| [misuse-status-as-text](misuse-status-as-text.kav) | misuse | negative | Text where the status goes |
| [recipes-a-not-found-page](recipes-a-not-found-page.kav) | recipes | positive | 200 for the home page, a 404 that names any other path |
| n/a | fails | | `text` can't fail: it builds a value |
| n/a | stages | | no capability, and no `require` the compiler can check against a value known while compiling (7.7): it gives the same result at every stage |
