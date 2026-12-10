# fn

`fn name(parameters) -> Result { body }` declares a function. The last expression is its result, `return` leaves early, and a function with no `->` gives nothing. Parameters never change, like a `const`. A full signature adds `! Error`, `uses`, contracts and examples, always in that order. Spec [3.1](../../../../docs/spec/03-functions.md#31-declaring-functions), [3.5](../../../../docs/spec/03-functions.md#35-the-full-signature), names [1.5](../../../../docs/spec/01-basics/05-names.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-price-times-count](basic-price-times-count.kav) | basic | positive | two Int parameters, the product as the last expression |
| [forms-declare.matrix.toml](forms-declare.matrix.toml) | forms | positive, negative; matrix, pairwise | parameter count × parameter type (values.toml) × result kind × form: fn, function in a type, generic fn, function value, lambda; bad: an argument left out |
| [forms-declare-inout.matrix.toml](forms-declare-inout.matrix.toml) | forms | positive, negative; matrix, pairwise | an `inout` parameter of each type, in a fn, a function in a type and a generic fn, given a `let`, a list item or a field; bad: a function value, a `const` |
| [forms-no-parameters](forms-no-parameters.kav) | forms | positive | no parameters: called directly, through a lambda, through a function value |
| [inputs-calls.matrix.toml](inputs-calls.matrix.toml) | inputs | positive, negative; matrix, pairwise | how a call is written (positional, named, reversed, defaults) × how each argument is made × where the call stands; bad, both on the `style` axis so no combination holds two: a name that is no parameter, a number where the name goes |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml × plain, optional result, default, generic, list, tuple result taken apart, record, function value, early `return` |
| [places.cases.toml](places.cases.toml) | places | positive, 11 rows | called from a module constant, `if`, `for`, `match`, a lambda, a task, a template, an argument, a `require`, a default, a method |
| [places-in-a-test](places-in-a-test.kav) | places | positive | called in a `test` block |
| [mix-match-in-a-loop](mix-match-in-a-loop.kav) | mix | positive | a function whose body is a `match`, called in a `for` loop |
| [mix-fail-and-catch](mix-fail-and-catch.kav) | mix | positive | `fail` leaves early, the caller's `catch` gives a default |
| [edges-underscore-parameters](edges-underscore-parameters.kav) | edges | positive | parameters `_seed` and `_`, never read |
| [edges-nine-parameters](edges-nine-parameters.kav) | edges | positive | nine parameters, no limit on how many (3.13) |
| [misuse-two-functions-one-name](misuse-two-functions-one-name.kav) | misuse | negative | no overloading |
| [misuse-name-not-snake-case](misuse-name-not-snake-case.kav) | misuse | negative | a camelCase function name |
| [misuse-nested-fn-in-main](misuse-nested-fn-in-main.kav) | misuse | negative | a `fn` inside `main` (`wrong-place`); fix: a lambda kept in a name |
| [misuse-nested-fn-in-a-method](misuse-nested-fn-in-a-method.kav) | misuse | negative | a `fn` inside a method; fix: the helper at the top of the file |
| [misuse-nested-fn-in-a-lambda](misuse-nested-fn-in-a-lambda.kav) | misuse | negative | a `fn` inside a lambda's block; fix: the helper at the top of the file |
| [misuse-nested-fn-in-a-loop](misuse-nested-fn-in-a-loop.kav) | misuse | negative | a `fn` inside a `for` body; fix: a lambda made before the loop |
| [misuse-nested-fn-in-a-match-arm](misuse-nested-fn-in-a-match-arm.kav) | misuse | negative | a `fn` inside a `match` arm's block; fix: a lambda in the arm |
| [misuse-nested-fn-in-a-spawned-block](misuse-nested-fn-in-a-spawned-block.kav) | misuse | negative | a `fn` inside `spawn { … }`; fix: the helper at the top of the file |
| [misuse-nested-fn-two-blocks-deep](misuse-nested-fn-two-blocks-deep.kav) | misuse | negative | a `fn` in an `if` inside a `for`; fix: a lambda |
| [misuse-nested-fn-generic](misuse-nested-fn-generic.kav) | misuse | negative | a generic `fn` inside `main`; fix: the generic fn at the top of the file |
| [misuse-nested-fn-with-uses](misuse-nested-fn-with-uses.kav) | misuse | negative | a `fn … uses Console` inside `main`; fix: the fn at the top of the file |
| [recipes-invoice-lines](recipes-invoice-lines.kav) | recipes | positive | invoice lines with defaults for count and discount |
| [stages-test-finds-an-overflow](stages-test-finds-an-overflow.kav) | stages | positive; failure under test | runs for main's price; `kavach test` finds the largest `Int`, which overflows |
| n/a | fails | | a function adds no failure of its own while running (3.1): what fails is its body, or a recursion too deep, which is [recursion's](../recursion/README.md) fails case (3.8) |
| [layout-parameters.matrix.toml](layout-parameters.matrix.toml) | layout | positive; matrix, pairwise | 0, 1, 2 and 9 parameters, with and without a default, × every type of values.toml × 15 layouts of the parameter list: one a line, `)` alone or on the last line, breaks before and after `:` and `=`, block and line comments, comment lines, blank lines, leading commas, tabs, CR LF |
| [layout-limits.matrix.toml](layout-limits.matrix.toml) | layout | positive; matrix, pairwise | the smallest and largest value of each whole-number and sized type, both given or the largest from its default, × 6 layouts |
| [layout-signature.matrix.toml](layout-signature.matrix.toml) | layout | positive; matrix, pairwise | `->`, `! E` and `uses` in each mix × every type × 7 layouts: on one line, each clause on its own line, `{` alone (3.5), comments after or between clauses |
| [layout-inout.matrix.toml](layout-inout.matrix.toml) | layout | positive; matrix, pairwise | an `inout` parameter of every type over lines, broken or commented between `inout` and its name, the call laid out the same |
| [layout-name-then-a-line-break](layout-name-then-a-line-break.kav) | layout | positive | `add` at a line's end ends the statement: the `(` line below is a tuple assignment, not a call |
| n/a | chain, nest | | covered by [inputs-calls.matrix.toml](inputs-calls.matrix.toml) (`at` axis) and [function-values](../function-values/README.md) |

The language sets no limit on the number of parameters and arguments ([3.13](../../../../docs/spec/03-functions.md#313-no-limit-on-parameters-and-arguments)), so there is no limit case. Many parameters arriving in place are checked by the conformance tests [thirty-two-parameters-arrive-in-place](../../../conformance/03-functions/thirty-two-parameters-arrive-in-place.kav) and [sixty-four-parameters-arrive-in-place](../../../conformance/03-functions/sixty-four-parameters-arrive-in-place.kav).

Already covered by the conformance tests, so not written again: [03-functions](../../../conformance/03-functions/README.md), for example [return-exits-early](../../../conformance/03-functions/return-exits-early.kav), [no-rest-parameters](../../../conformance/03-functions/no-rest-parameters.kav), [too-many-arguments-are-an-error](../../../conformance/03-functions/too-many-arguments-are-an-error.kav), [unused-result-is-an-error](../../../conformance/03-functions/unused-result-is-an-error.kav), [parameters-cannot-be-reassigned](../../../conformance/03-functions/parameters-cannot-be-reassigned.kav), [signature-order-is-fixed](../../../conformance/03-functions/signature-order-is-fixed.kav) and [zero-to-sixteen-parameters-arrive-in-place](../../../conformance/03-functions/zero-to-sixteen-parameters-arrive-in-place.kav).
