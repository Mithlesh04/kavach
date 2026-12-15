# std.window.scale

`win.scale() -> Float` gives how many pixels make one point on the window's screen: `2.0` on most high-DPI screens, and 1 on the fake window. Spec [14.22](../../../../docs/spec/14-standard-library/22-window/README.md), [11.5](../../../../docs/spec/11-testing/05-capabilities-are-faked.md#115-capabilities-are-faked-automatically).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-one-on-the-fake-window](basic-one-on-the-fake-window.kav) | basic | positive | 1 on the fake window |
| [layout-over-lines.cases.toml](../layout-over-lines.cases.toml) | layout | positive, 1 row | written over lines, with comments and spaces |
| [types-every-type.cases.toml](../types-every-type.cases.toml) | types | positive, 1 row | every type it takes or gives |
| [nest-inside-expressions.cases.toml](../nest-inside-expressions.cases.toml) | nest | positive, 1 row | inside other expressions, or with calls nested in it |
| [chain-results-feed-on.cases.toml](../chain-results-feed-on.cases.toml) | chain | positive, 1 row | its result feeds the next call |
| [places-reads-in-functions-blocks-and-tasks.cases.toml](../places-reads-in-functions-blocks-and-tasks.cases.toml) | places | positive, 7 rows | read in a function, a block, an `if`, a `match` arm, a lambda, a task and a loop |
| [mix-with-other-features.cases.toml](../mix-with-other-features.cases.toml) | mix | positive, 1 row | with control flow, optionals, records, lambdas and errors |
| [misuse-needs-capability.cases.toml](../misuse-needs-capability.cases.toml) | misuse | negative, 1 row | called where its capability isn't listed |
| [misuse-result-as-another-type.cases.toml](../misuse-result-as-another-type.cases.toml) | misuse | negative, 1 row | its result used as another type |
| [misuse-wrong-arguments.cases.toml](../misuse-wrong-arguments.cases.toml) | misuse | negative, 1 row | arguments missing, extra or of the wrong type |
| [recipes-columns-that-fit](recipes-columns-that-fit.kav) | recipes | positive | a small real task |
| n/a | forms | | one form only: a method with no arguments (the `_id` functions under it have no signature in the spec) |
| n/a | inputs | | it takes no arguments |
| n/a | edges | | the fake window is always at scale 1; other scales come from the machine's screens |
| n/a | fails | | the spec gives it no contract and no error, so correct code can't make it fail |
| n/a | stages | | it has no contract on a value, so a value known while compiling and one worked out while running give the same; a real window is never opened here, only `kavach test`'s fake (11.8) |
