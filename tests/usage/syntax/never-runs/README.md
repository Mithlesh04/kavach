# never-runs

Code that can never run gets a warning, with what to change: a `match` arm after one that matches everything or with an earlier arm's pattern, an `else if` an earlier condition already covers or repeats, and a `while` whose condition reads only variables the loop never changes, with nothing inside that leaves. `while true` gets no warning. Spec [4.7](../../../../docs/spec/04-control-flow.md#47-code-that-never-runs).

These are warnings. The spec's one refusal is a release build, which treats warnings as errors (12.7, not built yet): [misuse-release-build-refuses-it](misuse-release-build-refuses-it.kav). The other `misuse` case is a warning, as [format.md](../../format.md) allows. Its lines are marked `// warning: never-runs` (13.6). What `kavach fix` takes out is a tool's result, not a program's output.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-arm-after-a-catch-all](basic-arm-after-a-catch-all.kav) | basic | warning | an arm after `_` |
| [forms-else-if-covered-above](forms-else-if-covered-above.kav) | forms | warning | `total > 1000` after `total > 100` |
| [forms-else-if-repeats-a-condition](forms-else-if-repeats-a-condition.kav) | forms | warning | the same condition again |
| [forms-while-that-never-ends](forms-while-that-never-ends.kav) | forms | warning | a `while` whose condition can't change |
| [inputs.cases.toml](inputs.cases.toml) | inputs | warning, 9 rows | the covered `else if` reads a parameter (`<`, `>`, `>=`, `==`), a `Bool`, a `Float`, a `let`, a `const`, a condition with `and` |
| [types.matrix.toml](types.matrix.toml) | types | warning, matrix, pairwise | a repeated `==` test of every type in values.toml but the floats, in a function and in a lambda |
| [nest.cases.toml](nest.cases.toml) | nest | warning, 5 rows | in a `match` in a `match` arm, an `else if` in a `for`, an `if` in a `match` arm, a `match` in an `if`, two branches below the one that covers it |
| n/a | chain | | a warning gives no value; the `if` or `match` it is in chains as in [if](../if/README.md) and [match](../match/README.md) |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | warning | a repeated arm in a `match` inside a lambda |
| [mix-while-true-with-break](mix-while-true-with-break.kav) | mix | positive | `while true` gets no warning |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | no warning: a higher bound first, `>=` after `>`, two variables, a guarded `_`, a loop that changes its condition, one that breaks |
| [edges-ranges-that-overlap](edges-ranges-that-overlap.kav) | edges | positive | ranges that only overlap get no warning |
| [misuse-same-pattern-twice](misuse-same-pattern-twice.kav) | misuse | warning | an arm with an earlier arm's pattern |
| [misuse-release-build-refuses-it](misuse-release-build-refuses-it.kav) | misuse | negative | a release build stops on the warning (Known-bug: not built, 12.7) |
| n/a | fails | | the warning is found while compiling and changes nothing while running (4.7); the code it names never runs, so it can't fail |
| [recipes-shipping-bands](recipes-shipping-bands.kav) | recipes | positive | bands checked from the highest down |
| [conformance: match-arm-that-never-matches-warns](../../../conformance/04-control-flow/match-arm-that-never-matches-warns.kav) | basic | conformance | both kinds of dead arm |
| [conformance: else-if-that-is-never-true-warns](../../../conformance/04-control-flow/else-if-that-is-never-true-warns.kav) | forms | conformance | both kinds of dead `else if` |
| [conformance: while-that-never-ends-warns](../../../conformance/04-control-flow/while-that-never-ends-warns.kav) | forms | conformance | a `while` that never ends, and `while true` |
| [forms-inside-an-earlier-range.cases.toml](forms-inside-an-earlier-range.cases.toml) | forms | warning, 6 rows | a number, a character or a range inside an earlier arm's range |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | the warning comes from the code's shape alone, when compiling, and the code it names runs at no stage |
