# literal

A tagged literal. `literal name: T check f` declares a tag: `name"…"` is a `T`, and the checker `f` reads its text when the program is compiled, so a problem is a compile error. `param p` lets a tagged template take `{…}` values, and without it braces are text; `schema? "path"` gives the checker a file's text, or `""` when it is missing; a checker `fn f(text: String) -> T ! [LiteralProblem]` gives the value itself. Spec [10.15](../../../../docs/spec/10-modules-and-packages/15-tagged-literals.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-checked-text](basic-checked-text.kav) | basic | positive | a tag whose value holds its text |
| [forms-checker-gives-the-value](forms-checker-gives-the-value.kav) | forms | positive | `kib"64"` is the `Int` 65536 |
| [forms-template-with-parameters](forms-template-with-parameters.kav) | forms | positive | `param` writes `?` for each `{…}` |
| [forms-through-the-package](forms-through-the-package.kav) | forms | positive | `paths.route"…"` from a dependency |
| [forms-named-in-use](forms-named-in-use.kav) | forms | positive | `use paths.{route}`, then `route"…"` |
| [places-module-constant](places-module-constant.kav) | places | positive | a module constant's value |
| [places-tag-in-another-module](places-tag-in-another-module.kav) | places | positive | a pub tag from another module of the program |
| [mix-list-of-literals](mix-list-of-literals.kav) | mix | positive | literals in a list, mapped and joined |
| [mix-match-on-a-union-value](mix-match-on-a-union-value.kav) | mix | positive | a checker that gives a union, matched on |
| [misuse-checker-refuses-the-text](misuse-checker-refuses-the-text.kav) | misuse | negative | the checker finds a problem |
| [misuse-value-checker-fails](misuse-value-checker-fails.kav) | misuse | negative | the value checker fails |
| [misuse-checker-panics](misuse-checker-panics.kav) | misuse | negative | a checker that panics: a compile error on the literal's line |
| [misuse-tag-not-brought-in](misuse-tag-not-brought-in.kav) | misuse | negative | a dependency's tag written alone without `use` |
| [recipes-checked-port-numbers](recipes-checked-port-numbers.kav) | recipes | positive | port numbers checked when compiling |
| [stages-literal-in-a-function-never-called](stages-literal-in-a-function-never-called.kav) | stages | negative | a refused literal in a function never called |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 4 rows | in quotes and in backticks on one line; over lines, which drops the end line breaks and the common indentation, and keeps an empty line |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a tagged template's parameter from a `const`, a number, a call, an expression, a field, a `Bool`; the text gets `$1` |
| [types.cases.toml](types.cases.toml) | types | positive, 10 rows | a checker that gives an `Int`, `UInt8`, `Float`, `Float32`, `Bool`, `Char`, `String`, `[Int]`, a record, a union |
| [misuse-value-types.cases.toml](misuse-value-types.cases.toml) | misuse | negative, 4 rows | a checker that gives a dict, an optional, `Bytes` or `Decimal` is refused at the tag |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 7 rows | a literal in a record field, a default, a `match` arm, a dict, arithmetic, a template, an `if` in a loop |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | a literal's text then `split` and `len`, `upper`; a list value then `map`, `join` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | empty text in quotes and backticks, `\` and `{` raw in quotes, an escape and `\{` read in a template, Unicode |
| [edges-a-problem-marked-warning](edges-a-problem-marked-warning.kav) | edges | warning | a problem marked `warning` compiles with a warning |
| n/a | fails | | a literal is checked when compiling and its value made from constants (10.15): nothing of it runs while the program runs, so it has no failure of its own; a checker's refusal is a compile error (the `misuse` cases) |
| [misuse-column-not-in-the-schema-file](misuse-column-not-in-the-schema-file.kav) | misuse | negative | `schema?` with the file there: a column it doesn't name is refused |
| [misuse-checker-gives-a-fix](misuse-checker-gives-a-fix.kav) | misuse | negative | a problem with `fix: "select"`, which `kavach fix` writes in |

Conformance tests already cover: [tagged-literals-make-their-type](../../../conformance/10-modules/tagged-literals-make-their-type.kav), [tagged-literals-are-checked-when-compiled](../../../conformance/10-modules/tagged-literals-are-checked-when-compiled.kav), [tagged-template-parameters-in-order](../../../conformance/10-modules/tagged-template-parameters-in-order.kav), [a-tag-checker-can-give-the-value](../../../conformance/10-modules/a-tag-checker-can-give-the-value.kav), [a-tag-without-param-reads-braces-as-text](../../../conformance/10-modules/a-tag-without-param-reads-braces-as-text.kav), [quoted-tagged-literals-stay-raw](../../../conformance/10-modules/quoted-tagged-literals-stay-raw.kav), [triple-quoted-tagged-literals-are-not-kavach](../../../conformance/10-modules/triple-quoted-tagged-literals-are-not-kavach.kav), [escapes-under-a-tag-without-param](../../../conformance/10-modules/escapes-under-a-tag-without-param.kav), [an-optional-schema-file-may-be-missing](../../../conformance/10-modules/an-optional-schema-file-may-be-missing.kav), [an-optional-schema-file-is-read-when-there](../../../conformance/10-modules/an-optional-schema-file-is-read-when-there/src/main.kav), [a-tag-checker-can-suggest-a-fix](../../../conformance/10-modules/a-tag-checker-can-suggest-a-fix.kav).
