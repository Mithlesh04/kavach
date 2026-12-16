# break

`break` leaves the innermost loop; `break name` leaves the loop with that label.

Spec: [4.6 break and continue](../../../../docs/spec/04-control-flow.md#46-break-and-continue). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-stop-at-first](basic-stop-at-first.kav) | basic | positive | break leaves the loop at once, so the items after it are not visited. |
| [forms-labeled](forms-labeled.kav) | forms | positive | `break name` leaves the labeled outer loop from inside an inner one. |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | in an inner loop, an `if` in a `while`, a `match` arm block, a `catch` handler, labeled from three deep, a labeled `while`, a function called in a loop, an `on cores` loop |
| [places-match-arm](places-match-arm.kav) | places | positive | A match arm inside a loop may be a break, which leaves the loop. |
| [places-loop-inside-a-list-literal-for](places-loop-inside-a-list-literal-for.kav) | places | positive | A loop inside a list literal's `for` may use `break` for itself, and the round still gives its item. |
| [mix-retry-until-ready](mix-retry-until-ready.kav) | mix | positive | An endless while loop counts its rounds in a let and breaks when a check passes. |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 11 rows | the `none` arm of a guarded `match`, before a `try` fails, labeled from a `catch` handler, in a generic function, a method, a lambda's own loop, a spawned task, `while true` over a dict, the `else` of an `if let`, labeled over a dict of lists, `1..infinity` against a module constant |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 6 rows | the first round, the last, an empty list, a range with no end, `while true`, a range that holds nothing |
| [misuse-in-a-lambda](misuse-in-a-lambda.kav) | misuse | negative | A lambda's body is a function of its own, so a break inside it can't leave a loop outside. |
| [misuse-outside-a-loop.cases.toml](misuse-outside-a-loop.cases.toml) | misuse | negative, 3 rows | in a `catch` handler of a function, in a function called from a loop, in a `match` arm with no loop |
| [misuse-in-a-list-literal-for](misuse-in-a-list-literal-for.kav) | misuse | negative | `break` can't leave a list literal's `for`: put an `if` around the item instead. |
| [misuse-a-label-that-is-not-around](misuse-a-label-that-is-not-around.kav) | misuse | negative | `break row` inside `rows:` |
| [recipes-first-free-hour](recipes-first-free-hour.kav) | recipes | positive | A loop over the working hours stops at the first hour that isn't booked. |
| n/a | layout | | made by the tool from the cases above; `break` and its label are one line, and no line break changes its meaning (1.1) |
| n/a | inputs | | `break` takes no value (4.6): only an optional label, shown in [forms-labeled](forms-labeled.kav) |
| n/a | types | | `break` gives no value and has no type: as a `match` arm it leaves instead of giving one (4.3) |
| n/a | chain | | `break` leaves the loop and gives no value to chain (4.6) |
| n/a | fails | | `break` adds no failure while running: one outside a loop, past a lambda or naming a label that isn't around it is refused while compiling (4.6) |
| [stages-break-never-reached](stages-break-never-reached.kav) | stages | failure | A for over known numbers whose body can break is not checked while compiling, so when the break is never reached the index past the end panics while running. |
