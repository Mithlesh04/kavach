# string.count

`s.count(part: String) -> Int`: how many times `part` is in `s`, not counting overlaps. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-count-on-empty-text-and-runs](../../../conformance/14-standard-library/text-count-on-empty-text-and-runs.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-commas](basic-commas.kav) | basic | positive | count gives how many times a part is in the text. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | count takes its part from a parameter. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | count is added to inside a template to give how many fields a line has. |
| [chain-after-lower](chain-after-lower.kav) | chain | positive | count works on what lower gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-loops-match-and-records.cases.toml](mix-loops-match-and-records.cases.toml) | mix | positive, 7 rows | count on lines with enumerate, in a sum lambda, on words into a dict, in a match with a guard, in a record's method, with an example line, and through ?. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-test-instead-of-part](misuse-test-instead-of-part.kav) | misuse | negative | Text's count takes a part, not a test as a list's count does. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-check-csv-fields](recipes-check-csv-fields.kav) | recipes | positive | Check that each CSV line has as many fields as the header. |
| [recipes-unbalanced-brackets](recipes-unbalanced-brackets.kav) | recipes | positive | Point to the lines of code whose round brackets don't balance. |
| [recipes-reading-stats](recipes-reading-stats.kav) | recipes | positive | Count the sentences and words of a paragraph and the words per sentence. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
