# string.is_blank

`s.is_blank() -> Bool`: whether `s` has only spaces, tabs and line breaks, or nothing. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-only-spaces](basic-only-spaces.kav) | basic | positive | is_blank is true for text of only spaces. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | is_blank checks a form field given to a function. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-filter](nest-in-a-filter.kav) | nest | positive | is_blank is the test inside a filter. |
| [chain-after-split](chain-after-split.kav) | chain | positive | is_blank is mapped over the parts of a split. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| n/a | mix | | Nothing it does depends on another feature; the recipes case combines it with others |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | one row per case; each row says what it shows |
| [misuse-char-method-on-text](misuse-char-method-on-text.kav) | misuse | negative | is_whitespace is a Char method; text uses is_blank. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-skip-blank-lines](recipes-skip-blank-lines.kav) | recipes | positive | Print only the lines of a note that hold some text. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
