# char.is_whitespace

`c.is_whitespace() -> Bool`: whether `c` is white space: a space, a tab, a line break, and Unicode's other spaces. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [a-char-says-what-kind-it-is](../../../conformance/14-standard-library/a-char-says-what-kind-it-is.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-space](basic-space.kav) | basic | positive | is_whitespace is true for a space. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | is_whitespace takes a Char given to a function. |
| n/a | types | | It takes a Char and gives a Bool |
| [nest-in-a-count](nest-in-a-count.kav) | nest | positive | is_whitespace is the test inside a count. |
| [chain-after-index](chain-after-index.kav) | chain | positive | is_whitespace is called on a character read by index. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-text-loops-and-contracts.cases.toml](mix-text-loops-and-contracts.cases.toml) | mix | positive, 6 rows | is_whitespace in a chars loop with break, char arms and a guard, find_index with ??, a dict keyed by text, a require, a list of Chars printed |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-other-name](misuse-other-name.kav) | misuse | negative | The method is is_whitespace; is_space is not a method. |
| n/a | fails | | It never fails: every Char gives a Bool (14.2) |
| [recipes-squeeze-spaces](recipes-squeeze-spaces.kav) | recipes | positive | Collapse each run of white space in a line into one space, with none at the ends. |
| [recipes-indentation-kinds](recipes-indentation-kinds.kav) | recipes | positive | Count a file's lines by how they are indented: spaces, tabs, a mix, or not at all. |
| [recipes-make-white-space-visible](recipes-make-white-space-visible.kav) | recipes | positive | Show the white space of form inputs with visible marks, as an editor does, and count it. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
