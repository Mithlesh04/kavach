# text-builder.replace

`b.replace(start, end, text)`: puts `text` in place of characters `start..end`; positions past the end are clamped, and a `start` after `end` panics. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [text-builder-replace-start-after-end-panics](../../../conformance/02-types/text-builder-replace-start-after-end-panics.kav), [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-word](basic-first-word.kav) | basic | positive | replace puts text in place of the characters from start up to end. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-range-from-index-of](inputs-range-from-index-of.kav) | inputs | positive | replace takes a range worked out from where a part is found. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function and a loop |
| [mix-loops-matches-and-dicts.cases.toml](mix-loops-matches-and-dicts.cases.toml) | mix | positive, 5 rows | replace in a loop with if let, of what a match gives, in a record method, filling marks from a dict, with an end clamped inside a lambda |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-like-string-replace](misuse-like-string-replace.kav) | misuse | negative | A builder's replace takes a range of positions, not the text to find as String's replace does. |
| n/a | fails | | A start after the end panics: already a conformance test, linked above |
| [recipes-mask-a-password](recipes-mask-a-password.kav) | recipes | positive | Hide the password in a form line before it is logged. |
| [recipes-apply-spelling-fixes](recipes-apply-spelling-fixes.kav) | recipes | positive | Apply a spell checker's fixes to a sentence, last one first so earlier positions stay right. |
| [recipes-progress-bar](recipes-progress-bar.kav) | recipes | positive | Update a progress bar in place as work is done, changing only the bar and the percent. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
