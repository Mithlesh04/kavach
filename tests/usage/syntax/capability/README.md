# capability

`capability Name { fn method(…) -> T ! E }` names an outside system the code depends on. An ordinary type implements it like an interface; a call goes to the implementation the running agent was started with, or the one a test provides, and fails with `Denied` anywhere else. Every method's error type has `Denied(reason: String)`. Spec [8.2](../../../../docs/spec/08-capabilities-and-agents/02-declaring-capabilities.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-declare-implement-call](basic-declare-implement-call.kav) | basic | positive | declare, implement, start an agent with it, call |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 2 rows | granted whole or per method |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 6 rows | a call's arguments as parameters, literals, expressions, named, named in reverse, a `const` and a call |
| [types.cases.toml](types.cases.toml) | types | positive, values.toml rows | a method that takes and gives each built-in type |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | a call in a template, another call's argument, arithmetic, a loop, a lambda, another call's `catch`, an `if`, a `match` on its result |
| [nest-inferred-five-deep](nest-inferred-five-deep.kav) | nest | positive | five private functions with no `uses` infer Clock from the one that waits |
| [nest-lambda-through-pure-generics](nest-lambda-through-pure-generics.kav) | nest | positive | a lambda that waits, made where Clock is listed, called two levels down by pure generic functions |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 4 rows | a call's record feeds a field and `upper`, an item, `map` and `sum`, `len` |
| [places-task-in-handler](places-task-in-handler.kav) | places | positive | called from a task the handler spawned |
| [mix-test-gives-the-implementation](mix-test-gives-the-implementation.kav) | mix | positive | a `test` block gives the implementation with `with` |
| [mix-builtin-three-deep.cases.toml](mix-builtin-three-deep.cases.toml) | mix | positive, 29 rows | every built-in capability and narrowed form, listed at each of three levels |
| [mix-wider-grant-covers-a-narrower-one.cases.toml](mix-wider-grant-covers-a-narrower-one.cases.toml) | mix | positive, 7 rows | `Fs` covers `Fs.read` and a folder, `Net` a host, `Process` one program, two levels down |
| [mix-closures-made-in-one-function-called-in-another](mix-closures-made-in-one-function-called-in-another.kav) | mix | positive | closures that wait, kept in a list and called by a pure function |
| [mix-interface-method-through-a-generic-bound](mix-interface-method-through-a-generic-bound.kav) | mix | positive | an interface method lists Clock; a generic bound and an interface value call it |
| [mix-nested-spawn-in-a-handler](mix-nested-spawn-in-a-handler.kav) | mix | positive | a capability call two tasks deep in a handler goes to the agent's implementation |
| [mix-nested-tasks-keep-the-folder](mix-nested-tasks-keep-the-folder.kav) | mix | positive | tasks two deep keep `Fs.read("./data")`: outside it, and back out with `..`, nothing is there |
| [mix-time-limit-at-the-middle-level](mix-time-limit-at-the-middle-level.kav) | mix | positive | `within` at the middle level cuts only the bottom task; the top gets the fallback |
| [mix-time-limit-at-the-top-cuts-every-level](mix-time-limit-at-the-top-cuts-every-level.kav) | mix | positive | `.timeout` at the top stops every level below, runs the middle's cleanup, then fails |
| [mix-cancel-reaches-the-nested-task](mix-cancel-reaches-the-nested-task.kav) | mix | positive | cancelling a task cancels the task it spawned, whose cleanup runs first |
| [mix-fake-files-three-deep-in-a-test](mix-fake-files-three-deep-in-a-test.kav) | mix | positive | `with Fs = fake`: files written and read three calls down stay in memory |
| [mix-fake-clock-three-deep-in-a-test](mix-fake-clock-three-deep-in-a-test.kav) | mix | positive | `with Clock = fake`: three waits of an hour move the clock on three hours at once |
| [mix-fake-env-secret-in-a-test](mix-fake-env-secret-in-a-test.kav) | mix | positive | `with Env = fake`: the key is unset or generated, a secret; only its revealed length comes back |
| [mix-test-gets-each-device-fake.cases.toml](mix-test-gets-each-device-fake.cases.toml) | mix | positive, 2 rows | a test given `Clipboard` or `Serial` gets the fake, two calls down |
| [mix-secret-key-in-the-implementation](mix-secret-key-in-the-implementation.kav) | mix | positive | an implementation keeps a key from `env` in a secret field; only its revealed length leaves |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 4 rows | a method with no arguments, one that gives nothing, three methods, a fixed answer |
| [misuse-implementation-misses-a-method](misuse-implementation-misses-a-method.kav) | misuse | negative | an implementation without one of the methods |
| [misuse-missing-at-each-depth.matrix.toml](misuse-missing-at-each-depth.matrix.toml) | misuse | negative, 1 matrix | each built-in capability but `Console`, missing in a function two, three or five calls above its use |
| [misuse-pub-without-uses-through-a-chain.cases.toml](misuse-pub-without-uses-through-a-chain.cases.toml) | misuse | negative, 3 rows | a `pub` function with no `uses` that reaches Clock through one, two or four private functions: the error is on its `fn` line |
| [misuse-missing-in-each-place.cases.toml](misuse-missing-in-each-place.cases.toml) | misuse | negative, 7 rows | Clock missing for a closure, a function value, a lambda argument, a spawned call and block, `.timeout`, a method |
| [misuse-generic-bound-method-needs-more](misuse-generic-bound-method-needs-more.kav) | misuse | negative | a generic function bound by an interface lists less than the interface method uses |
| [misuse-declared-capability-not-listed](misuse-declared-capability-not-listed.kav) | misuse | negative | a declared capability missing from a caller's `uses` |
| [misuse-std-call-needs-its-module-capability.cases.toml](misuse-std-call-needs-its-module-capability.cases.toml) | misuse | negative, 9 rows | a call into `std.fs`, `time`, `random`, `uuid`, `cli`, `net`, `clipboard`, `devices`, `system` without its capability (14.1) |
| [misuse-test-reaches-files-without-uses](misuse-test-reaches-files-without-uses.kav) | misuse | negative | a `test` block without `uses Fs` reaches files through two calls |
| [misuse-secret-to-a-capability-method](misuse-secret-to-a-capability-method.kav) | misuse | negative | a secret from `env` passed to a capability method whose parameter isn't secret |
| [fails-no-implementation-outside-an-agent](fails-no-implementation-outside-an-agent.kav) | fails | failure | outside an agent and a test, a call fails with `Denied("no implementation of …")` |
| [fails-denied-caught-five-levels-up](fails-denied-caught-five-levels-up.kav) | fails | failure | `Denied` from a call five levels down, passed up with `try`, matched at the top |
| [recipes-notifier-collects-messages](recipes-notifier-collects-messages.kav) | recipes | positive | a shipper tells each customer through a declared capability |
| n/a | layout | | made by the tool from the cases above; no line break changes a capability's meaning (1.1) |
| [stages-generated-answer-breaks-ensure](stages-generated-answer-breaks-ensure.kav) | stages | failure | kavach test fakes a declared capability: each call gives a generated success value, so a Quote with a price of -1 is tried, and an ensure that trusts the price fails there. |

Already in the conformance tests: the error type needs `Denied`, a call outside an agent is `Denied` ([tests/conformance/08-capabilities](../../../conformance/08-capabilities/README.md)).
