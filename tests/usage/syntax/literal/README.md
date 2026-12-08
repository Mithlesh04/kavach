# literal

A tagged literal. `literal name: T check f` declares a tag: `name"…"` is a `T`, and the checker `f` reads its text when the program is compiled, so a problem is a compile error. `param p` lets a tagged template take `{…}` values; a checker `fn f(text: String) -> T ! [LiteralProblem]` gives the value itself. Spec [10.15](../../../../docs/spec/10-modules-and-packages/15-tagged-literals.md).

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

Conformance tests already cover: [tagged-literals-make-their-type](../../../conformance/10-modules/tagged-literals-make-their-type.kav), [tagged-literals-are-checked-when-compiled](../../../conformance/10-modules/tagged-literals-are-checked-when-compiled.kav), [tagged-template-parameters-in-order](../../../conformance/10-modules/tagged-template-parameters-in-order.kav), [a-tag-checker-can-give-the-value](../../../conformance/10-modules/a-tag-checker-can-give-the-value.kav), [a-tag-without-param-reads-braces-as-text](../../../conformance/10-modules/a-tag-without-param-reads-braces-as-text.kav), [quoted-tagged-literals-stay-raw](../../../conformance/10-modules/quoted-tagged-literals-stay-raw.kav), [triple-quoted-tagged-literals-are-not-kavach](../../../conformance/10-modules/triple-quoted-tagged-literals-are-not-kavach.kav).
