# string.lower

`s.lower() -> String`: `s` in small letters. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-capital-letters](basic-capital-letters.kav) | basic | positive | lower gives the text in small letters. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter-and-constant](inputs-parameter-and-constant.kav) | inputs | positive | lower works on a parameter and on a constant. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | lower is called inside a template. |
| [chain-then-contains](chain-then-contains.kav) | chain | positive | contains after lower finds a word whatever its case. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-match-dicts-and-lambdas.cases.toml](mix-match-dicts-and-lambdas.cases.toml) | mix | positive, 7 rows | lower in match arms, as a dict key in a loop over words, in find and sort_by lambdas, with unique, in a record's method, and against a module constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | one row per case; each row says what it shows |
| [misuse-extra-argument](misuse-extra-argument.kav) | misuse | negative | lower takes no argument. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-same-email](recipes-same-email.kav) | recipes | positive | Tell whether two typed emails are the same, ignoring case and spaces around them. |
| [recipes-commands-in-any-case](recipes-commands-in-any-case.kav) | recipes | positive | Read commands typed in any case into a union, keeping the text of ones it doesn't know. |
| [recipes-tidy-tags](recipes-tidy-tags.kav) | recipes | positive | Tidy a post's tags: trim them, make them small letters, keep each once and sort them. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
