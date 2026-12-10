# text-builder.push

`b.push(text)`: adds a `String` or a `StrView` at the end of `b`, in place; `b` is a `let`. Spec [2.18](../../../../docs/spec/02-types/18-text-views.md).

Conformance: [builder-push-takes-only-text](../../../conformance/02-types/builder-push-takes-only-text.kav), [text-builder-changes-need-let](../../../conformance/02-types/text-builder-changes-need-let.kav), [text-builders-change-in-place](../../../conformance/02-types/text-builders-change-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-text](basic-add-text.kav) | basic | positive | push adds text at the end of a builder. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-text-view-and-template](inputs-text-view-and-template.kav) | inputs | positive | push takes a String from a variable, a StrView and a template. |
| n/a | types | | It takes and gives fixed types (2.18), with no generics |
| n/a | nest | | It is called inside other calls in the recipes case |
| n/a | chain | | Its result is used by the other cases |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | push runs in a for loop, adding a comma before every item but the first. |
| [mix-loops-matches-and-optionals.cases.toml](mix-loops-matches-and-optionals.cases.toml) | mix | positive, 6 rows | push in a lines loop, of what a match gives, from a dict into a template, with if let on a record field, through inout, of split views |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-append](misuse-append.kav) | misuse | negative | A builder adds text with push; append is not a method. |
| [misuse-char](misuse-char.kav) | misuse | negative | push adds text, not a Char: a Char goes in with push_char |
| n/a | fails | | It never fails (2.18) |
| [recipes-html-list](recipes-html-list.kav) | recipes | positive | Build an HTML list from a list of items. |
| [recipes-markdown-table](recipes-markdown-table.kav) | recipes | positive | Build a Markdown table of an order's lines for a README or a chat message. |
| [recipes-json-by-hand](recipes-json-by-hand.kav) | recipes | positive | Write a list of users as compact JSON by hand, with commas only between the objects. |
| n/a | stages | | The spec gives no check while compiling for a builder (2.18): it runs the same with literals |
