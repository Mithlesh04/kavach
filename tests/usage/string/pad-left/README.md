# string.pad_left

`s.pad_left(width: Int, fill: Char = ' ') -> String`: `s` with `fill` added before it until it is `width` characters long; `width` is at most 1,000,000. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-already-wide-enough-is-not-padded](../../../conformance/14-standard-library/text-already-wide-enough-is-not-padded.kav), [text-pad-counts-code-points](../../../conformance/14-standard-library/text-pad-counts-code-points.kav), [text-pad-fill-must-be-a-char](../../../conformance/14-standard-library/text-pad-fill-must-be-a-char.kav), [text-pad-left-width-over-a-million-panics](../../../conformance/14-standard-library/text-pad-left-width-over-a-million-panics.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-spaces](basic-spaces.kav) | basic | positive | pad_left adds spaces before text until it is that wide. |
| n/a | forms | | The named `fill:` is in inputs-variable-and-named-fill; there is no other form |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable-and-named-fill](inputs-variable-and-named-fill.kav) | inputs | positive | pad_left takes its width from a variable and its fill by name. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | pad_left lines up prices inside a template. |
| [chain-after-upper](chain-after-upper.kav) | chain | positive | pad_left works on what upper gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-loops-records-and-lambdas.cases.toml](mix-loops-records-and-lambdas.cases.toml) | mix | positive, 6 rows | pad_left in a loop over a dict in a template, after a match guard, in a map lambda with a named fill, to the widest line, through ?., and in a record's method |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | one row per case; each row says what it shows |
| [misuse-text-width](misuse-text-width.kav) | misuse | negative | pad_left's width is an Int, not text. |
| n/a | fails | | A width over 1,000,000 panics: already a conformance test, linked above |
| [recipes-bill-with-prices](recipes-bill-with-prices.kav) | recipes | positive | Print a bill with the names lined up on the left and the prices on the right. |
| [recipes-invoice-numbers](recipes-invoice-numbers.kav) | recipes | positive | Write invoice numbers with leading zeros to six digits. |
| [recipes-scoreboard](recipes-scoreboard.kav) | recipes | positive | Print a scoreboard, highest first, with names on the left and scores lined up on the right. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
