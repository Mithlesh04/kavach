# text-builder.insert

`b.insert(at, text)`: puts `text` before character `at`; a position past the end is clamped. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-at-the-start](basic-at-the-start.kav) | basic | positive | insert puts text before the character at a position. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-position-from-index-of](inputs-position-from-index-of.kav) | inputs | positive | insert takes a position worked out with index_of. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-optionals-and-lambdas.cases.toml](mix-loops-optionals-and-lambdas.cases.toml) | mix | positive, 6 rows | insert in a while loop from the end, of what a match on an optional gives, after index_of with if let, inside a lambda, from tuples, counting characters |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-arguments-swapped](misuse-arguments-swapped.kav) | misuse | negative | insert takes the position first, then the text. |
| n/a | fails | | It never fails: a position past the end is clamped (2.18) |
| [recipes-country-code](recipes-country-code.kav) | recipes | positive | Add the country code to a phone number that doesn't have one. |
| [recipes-table-of-contents-on-top](recipes-table-of-contents-on-top.kav) | recipes | positive | Build a document's sections, then insert a contents line at the very top once all headings are known. |
| [recipes-currency-sign](recipes-currency-sign.kav) | recipes | positive | Put the rupee sign in front of each amount, after the minus sign when there is one. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
