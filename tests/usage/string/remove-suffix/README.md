# string.remove_suffix

`s.remove_suffix(p: String) -> String`: `s` without `p` at its end, once; `s` itself when it doesn't end with `p`. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-remove-prefix-takes-one-copy](../../../conformance/14-standard-library/text-remove-prefix-takes-one-copy.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-extension](basic-extension.kav) | basic | positive | remove_suffix takes a part off the end of text. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | remove_suffix takes its part from a parameter. |
| [types-char-part](types-char-part.kav) | types | positive | remove_suffix takes a Char too |
| [nest-in-a-conversion](nest-in-a-conversion.kav) | nest | positive | remove_suffix is called inside a conversion to read a size like 12px. |
| [chain-after-trim-end](chain-after-trim-end.kav) | chain | positive | remove_suffix after trim_end takes a slash off a path written with a line break. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-file-names.cases.toml](mix-file-names.cases.toml) | mix | positive, 7 rows | in lambdas, match guards, a loop over a dict, if let with index_of, a method's default, a while loop, fail, try and match |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-no-part](misuse-no-part.kav) | misuse | negative | remove_suffix needs the part to take off. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-page-title](recipes-page-title.kav) | recipes | positive | Turn a Markdown file name into a page title. |
| [recipes-parcel-weights](recipes-parcel-weights.kav) | recipes | positive | Add up parcel weights written in kg or g, skipping ones that aren't numbers. |
| [recipes-singular-labels](recipes-singular-labels.kav) | recipes | positive | Label counts with a word in the singular when the count is one, made from its plural. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
