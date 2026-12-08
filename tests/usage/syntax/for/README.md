# for

`for name in values { … }` runs once per item of a list, range, dict or other sequence. The loop's name is a `const` for each round, and may take the item apart.

Spec: [4.4 for](../../../../docs/spec/04-control-flow.md#44-for). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-names](basic-names.kav) | basic | positive | for runs its body once for each item of a list, in order. |
| [forms-dict-pairs](forms-dict-pairs.kav) | forms | positive | for over a dict gives each key and value, in the order they were added. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 7 rows | lists, ranges, enumerate, chars, tuples and a call's list |
| [places-return-from-loop](places-return-from-loop.kav) | places | positive | A return inside a for loop in a function leaves the loop and the function. |
| [places-script](places-script.kav) | places | positive | A for loop runs at the top level of a script. |
| [mix-nested-table](mix-nested-table.kav) | mix | positive | Two nested for loops build each line of a small times table. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | empty and one-number ranges, empty text |
| [misuse-assign-loop-name](misuse-assign-loop-name.kav) | misuse | negative | The loop's name is a const for each round, so it can't be given a new value. |
| [misuse-in-outside-a-for](misuse-in-outside-a-for.kav) | misuse | negative | `in` belongs to `for` alone: `x in xs` in a condition is another language's habit, refused with `xs.contains(x)` (Known-bug) |
| [recipes-average-and-best](recipes-average-and-best.kav) | recipes | positive | One for loop over a dict of scores adds them up and finds the best student. |
| [stages-range-worked-out-while-running](stages-range-worked-out-while-running.kav) | stages | failure | A for over a range whose end is worked out while running is not checked for its rounds, so reading past a list's end panics in the round that does. |
| [conformance: a-known-loop-that-always-panics-is-an-error](../../../conformance/01-basics/a-known-loop-that-always-panics-is-an-error.kav) | stages | conformance | the same loop over known numbers is refused while compiling; already a conformance test, linked, not copied |
