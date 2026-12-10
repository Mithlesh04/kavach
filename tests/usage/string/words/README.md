# string.words

`s.words() -> [String]`: the parts of `s` between runs of spaces, tabs and line breaks. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-title-and-words-in-any-script](../../../conformance/14-standard-library/text-title-and-words-in-any-script.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-runs-of-spaces](basic-runs-of-spaces.kav) | basic | positive | words gives the parts of text between runs of spaces. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | words splits a parameter at tabs and line breaks too. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-for-loop](nest-in-a-for-loop.kav) | nest | positive | words runs in the header of a for loop. |
| [chain-map-lengths](chain-map-lengths.kav) | chain | positive | The length of each word is mapped from words. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-counting.cases.toml](mix-counting.cases.toml) | mix | positive, 8 rows | in dict counts, a loop over lines, a match on the first word, max_by, a set in filter, a record with an example, sum, while and break |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-separator-argument](misuse-separator-argument.kav) | misuse | negative | words takes no separator; split takes one. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-word-count](recipes-word-count.kav) | recipes | positive | Count the words of a short essay, as an editor shows them. |
| [recipes-longest-word](recipes-longest-word.kav) | recipes | positive | Find the longest word of each sentence, the first one on a tie. |
| [recipes-top-three-words](recipes-top-three-words.kav) | recipes | positive | List the three most used words of a text, ignoring case. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
