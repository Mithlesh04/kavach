# str-view.len

`v.len() -> Int`: how many characters the view holds, counted as a `String`'s `len` counts them. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic.cases.toml](../basic.cases.toml) | basic | positive, row `len` | the length of a view |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs.cases.toml](../inputs.cases.toml) | inputs | positive, row `len-of-a-builder-view` | the view a `TextBuilder` gives |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| [nest.cases.toml](../nest.cases.toml) | nest | positive, row `len` | two lengths inside a subtraction |
| n/a | chain | | It gives an `Int`; the nest and recipes cases use it in arithmetic |
| n/a | places | | A method call is an expression and goes wherever its view does; the places cases show a view in a task, a lambda and a list |
| n/a | mix | | Nothing it does depends on another feature; the recipes combine it with others |
| [edges.cases.toml](../edges.cases.toml) | edges | positive, 3 rows `len-…` | empty, Devanagari, a slice past the end |
| [misuse.cases.toml](../misuse.cases.toml) | misuse | negative, row `len` | an argument it doesn't take |
| n/a | fails | | It never fails (2.18) |
| [recipes-indent-of-each-line](../trim-start/recipes-indent-of-each-line.kav) | recipes | positive | indents measured from two lengths |
| [recipes-longest-word-of-each-line](recipes-longest-word-of-each-line.kav) | recipes | positive | the longest word of each line |
| [recipes-wrap-text-at-a-width](recipes-wrap-text-at-a-width.kav) | recipes | positive | text wrapped by the words' lengths |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (2.18) |
