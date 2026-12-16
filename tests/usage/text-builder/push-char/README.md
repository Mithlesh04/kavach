# text-builder.push_char

`b.push_char(c)`: adds the `Char` `c` at the end of `b`, in place. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-a-char](basic-add-a-char.kav) | basic | positive | push_char adds one Char at the end of a builder. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-from-a-loop](inputs-from-a-loop.kav) | inputs | positive | push_char takes each Char of a loop that keeps only the letters. |
| [inputs-one-letter-text](inputs-one-letter-text.kav) | inputs | positive | Text of one letter written in the call is a Char, so push_char takes it as it takes 'i'. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-matches-and-records.cases.toml](mix-loops-matches-and-records.cases.toml) | mix | positive, 6 rows | push_char in a chars loop with else if, of what a match gives, with if let in a words loop, in a while loop, from a record field, from a code point |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-text-argument](misuse-text-argument.kav) | misuse | negative | push_char takes a Char; text in quotes is a String, which push adds. |
| n/a | fails | | It never fails (2.18) |
| [recipes-group-digits](recipes-group-digits.kav) | recipes | positive | Write a number with a comma between each group of three digits. |
| [recipes-escape-csv-fields](recipes-escape-csv-fields.kav) | recipes | positive | Write CSV fields, quoting those with commas or quotes and doubling each quote inside. |
| [recipes-run-length-encoding](recipes-run-length-encoding.kav) | recipes | positive | Shorten text by run-length encoding: each run of one character becomes its count and the character. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
