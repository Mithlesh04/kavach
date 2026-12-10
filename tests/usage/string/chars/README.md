# string.chars

`s.chars() -> [Char]`: the characters of `s`, one `Char` per code point. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-chars-are-code-points](../../../conformance/14-standard-library/text-chars-are-code-points.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-list-of-chars](basic-list-of-chars.kav) | basic | positive | chars gives the characters of a text as a list of Char. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | chars works on a parameter, to count its vowels. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-for-loop](nest-in-a-for-loop.kav) | nest | positive | chars is walked by a for loop, printing each code point. |
| [chain-reverse-and-join](chain-reverse-and-join.kav) | chain | positive | chars, a reversed slice and join turn text around. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-match-loops-and-tasks.cases.toml](mix-match-loops-and-tasks.cases.toml) | mix | positive, 7 rows | chars through a match into a dict, in count and filter lambdas, first with ??, a tuple result, a template, unique, and a spawned task |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-list-of-strings](misuse-list-of-strings.kav) | misuse | negative | chars gives a list of Char, not of String. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-check-a-pin](recipes-check-a-pin.kav) | recipes | positive | Accept a PIN only when it is four characters, all digits. |
| [recipes-letter-frequency](recipes-letter-frequency.kav) | recipes | positive | Count each letter of a phrase, most frequent first, as a word game shows them. |
| [recipes-caesar-cipher](recipes-caesar-cipher.kav) | recipes | positive | Hide a message with a Caesar shift of 3 and read it back with a shift of 23. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
