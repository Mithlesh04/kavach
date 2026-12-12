# comments

Comments: `// a line`, `/* a block */` (block comments nest and may sit between any two tokens), and `/// a doc comment` for the declaration below it.

Spec: [1.2 Comments](../../../../docs/spec/01-basics/02-comments.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-line-comment](basic-line-comment.kav) | basic | positive | A line comment above a statement is skipped and the statement runs. |
| [forms-doc-comment](forms-doc-comment.kav) | forms | positive | A doc comment of three slashes describes the function below it and changes nothing it does. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | line and block comments in different spots of a line |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 6 rows | a block comment over lines after `=`, between operands, in arguments; `///` over lines; after a brace; on lines of its own |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 4 rows | block comments three deep, a line comment inside a block, `/*` inside a line comment, code with comments put aside |
| [places-across-lines](places-across-lines.kav) | places | positive | A block comment that spans a line break inside a statement doesn't end the statement. |
| [places-type-and-match](places-type-and-match.kav) | places | positive | Comments may sit beside a type's declaration and between the arms of a match. |
| [mix-slashes-in-text](mix-slashes-in-text.kav) | mix | positive | Comment marks inside quoted text and templates are text, not comments. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 7 rows | an empty `//` and `/**/`, Unicode, quotes and braces, only stars, before everything, five hundred letters |
| [misuse-nested-left-open](misuse-nested-left-open.kav) | misuse | negative | Block comments nest, so a comment with one inside needs two closing marks. |
| [recipes-documented-helper](recipes-documented-helper.kav) | recipes | positive | A helper has a doc comment, a line comment inside it, and its calls carry comments too. |
| n/a | inputs | | a comment takes nothing: it is left out before checking (1.2) |
| n/a | types | | a comment has no value and no type (1.2) |
| n/a | chain | | a comment gives no value to chain (1.2) |
| n/a | fails | | comments are left out before checking, so nothing about them can fail while running; an unclosed `/*` is a compile error, in [misuse-nested-left-open](misuse-nested-left-open.kav) |
| n/a | stages | | comments are left out before checking, so no stage sees them |
