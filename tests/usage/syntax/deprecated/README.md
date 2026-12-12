# deprecated

`deprecated "message" fix replacement(args)`, on its own line before a function (after its doc comment, before `pub`), marks the function as old. Each call gives a warning that shows the message; the function still runs. `fix` is optional: `kavach fix` rewrites calls with it. Spec [12.6](../../../../docs/spec/12-maintainability.md#126-deprecation-with-automatic-migration).

Its lines are marked `// warning: deprecated` (13.6). What `kavach fix` writes is a tool's result, not a program's output, so no case checks it.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-call-warns](basic-call-warns.kav) | basic | warning | a call warns, and the function runs |
| [forms-without-fix](forms-without-fix.kav) | forms | warning | only a message, no `fix` |
| [forms-after-doc-comment-before-pub](forms-after-doc-comment-before-pub.kav) | forms | warning | between a doc comment and `pub` |
| [inputs.cases.toml](inputs.cases.toml) | inputs | warning, 6 rows | called with a literal, a const, an expression, a call, both arguments by place and by name |
| [nest.cases.toml](nest.cases.toml) | nest | warning, 6 rows | called inside arithmetic, a template, a list, an if's condition, its replacement's argument, a match |
| [chain.cases.toml](chain.cases.toml) | chain | warning, 4 rows | `max`, `abs`, `String` then `len`, `map` after the call |
| [places-in-another-module](places-in-another-module.kav) | places | warning | called through its module's name |
| [mix-call-in-a-lambda](mix-call-in-a-lambda.kav) | mix | warning | called inside a lambda given to `map` |
| [edges-never-called](edges-never-called.kav) | edges | positive | nothing calls it: no warning, and `kavach test` passes |
| [edges.cases.toml](edges.cases.toml) | edges | warning, 4 rows | a Devanagari message; a `fix` with a literal, by name, with an operator |
| [edges-fix-puts-an-argument-in-parentheses](edges-fix-puts-an-argument-in-parentheses.kav) | edges | warning | `kavach fix` writes `half(a + b)` as `half_of((a + b) * 2)` |
| [misuse-before-a-const](misuse-before-a-const.kav) | misuse | negative | before a module constant |
| [conformance: deprecated-goes-before-a-function](../../../conformance/12-maintainability/deprecated-goes-before-a-function.kav) | misuse | conformance | before a type |
| [conformance: deprecated-fix-names-must-exist](../../../conformance/12-maintainability/deprecated-fix-names-must-exist.kav) | misuse | conformance | a `fix` naming a function that doesn't exist |
| [recipes-rename-a-function](recipes-rename-a-function.kav) | recipes | warning | an old function kept for its callers |
| [stages-warns-for-a-call-only-a-test-makes](stages-warns-for-a-call-only-a-test-makes.kav) | stages | warning; passes under test | `check` warns about a call only a test block makes; the test still passes |
| n/a | layout | | made by the tool from other cases |
| n/a | types | | `deprecated` is a mark on a function, not a value: it takes and gives no type (12.6); the function's own types are [fn's](../fn/README.md) |
| n/a | fails | | a deprecated function runs as it would without the mark: 12.6 adds only a warning where it is called, nothing while running |
