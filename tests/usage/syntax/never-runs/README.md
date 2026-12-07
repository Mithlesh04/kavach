# never-runs

Code that can never run gets a warning, with what to change: a `match` arm after one that matches everything or with an earlier arm's pattern, an `else if` an earlier condition already covers or repeats, and a `while` whose condition reads only variables the loop never changes, with nothing inside that leaves. `while true` gets no warning. Spec [4.7](../../../../docs/spec/04-control-flow.md#47-code-that-never-runs).

These are warnings, never errors, so the item has no negative case: its `misuse` case is a warning, as [format.md](../../format.md) allows. 13.6 gives the warning no code yet, so its lines are marked `// warning: check`. What `kavach fix` takes out is a tool's result, not a program's output.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-arm-after-a-catch-all](basic-arm-after-a-catch-all.kav) | basic | warning | an arm after `_` |
| [forms-else-if-covered-above](forms-else-if-covered-above.kav) | forms | warning | `total > 1000` after `total > 100` |
| [forms-else-if-repeats-a-condition](forms-else-if-repeats-a-condition.kav) | forms | warning | the same condition again |
| [forms-while-that-never-ends](forms-while-that-never-ends.kav) | forms | warning | a `while` whose condition can't change |
| [places-in-a-lambda](places-in-a-lambda.kav) | places | warning | a repeated arm in a `match` inside a lambda |
| [mix-while-true-with-break](mix-while-true-with-break.kav) | mix | positive | `while true` gets no warning |
| [misuse-same-pattern-twice](misuse-same-pattern-twice.kav) | misuse | warning | an arm with an earlier arm's pattern |
| [recipes-shipping-bands](recipes-shipping-bands.kav) | recipes | positive | bands checked from the highest down |
| [conformance: match-arm-that-never-matches-warns](../../../conformance/04-control-flow/match-arm-that-never-matches-warns.kav) | basic | conformance | both kinds of dead arm |
| [conformance: else-if-that-is-never-true-warns](../../../conformance/04-control-flow/else-if-that-is-never-true-warns.kav) | forms | conformance | both kinds of dead `else if` |
| [conformance: while-that-never-ends-warns](../../../conformance/04-control-flow/while-that-never-ends-warns.kav) | forms | conformance | a `while` that never ends, and `while true` |
| n/a | layout | | made by the tool from other cases |
| n/a | stages | | the warning comes from the code's shape alone, when compiling, and the code it names runs at no stage |
