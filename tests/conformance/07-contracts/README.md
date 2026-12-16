# 7. Contracts

Conformance tests for spec chapter [7. Contracts](../../../docs/spec/07-contracts.md). Format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 7.1, 7.4 | [require-failure-panics.kav](require-failure-panics.kav) | A false `require` is a panic that shows the contract. | panic |
| 7.2 | [ensure-sees-values-before-the-call.kav](ensure-sees-values-before-the-call.kav) | In `ensure`, parameters are the values from before the call. | runs |
| 7.2 | [ensure-skipped-on-error.kav](ensure-skipped-on-error.kav) | `ensure` is checked only when the function succeeds. | runs |
| 7.2, 7.4 | [ensure-failure-panics.kav](ensure-failure-panics.kav) | A false `ensure` is a panic that shows the contract. | panic |
| 7.3, 7.4 | [invariant-checked-on-change.kav](invariant-checked-on-change.kav) | An invariant is checked when a value is changed. | panic |
| 7.3 | [invariant-checked-when-a-field-list-grows.kav](invariant-checked-when-a-field-list-grows.kav) | An invariant is checked when a list in a field grows by `push`, and only on the changed value. | panic |
| 7.3 | [invariant-checked-on-every-path-of-a-change.kav](invariant-checked-on-every-path-of-a-change.kav) | An invariant is checked after a change to a field of a variable, of an `inout` parameter or of a record inside another, whichever field changes. | panic |
| 7.3 | [a-costly-invariant-changed-in-a-loop-warns.kav](a-costly-invariant-changed-in-a-loop-warns.kav) | A change inside a loop to a value whose invariant walks a collection is a warning; outside a loop, or with an invariant that walks nothing, none. | runs |
| 7.3 | [try-makes-a-value-whose-invariant-may-not-hold.kav](try-makes-a-value-whose-invariant-may-not-hold.kav) | `try T(...)` and `T(...) catch e => ...` fail with an `InvariantError` naming the type and the first broken invariant, instead of panicking. | runs |
| 7.3 | [a-value-made-in-the-fields-still-panics.kav](a-value-made-in-the-fields-still-panics.kav) | Under `try` or `catch`, only the value made there fails; one made inside its fields still panics. | panic |
| 7.3, 7.4 | [invariant-checked-on-create.kav](invariant-checked-on-create.kav) | An invariant is checked when a value is created. | panic |
| 7.3 | [invariants-call-methods-on-fields.kav](invariants-call-methods-on-fields.kav) | An invariant may call methods on the fields it names, in native code as in the interpreter. | panic |
| 7.3, 2.9 | [a-generic-type-checks-its-invariant.kav](a-generic-type-checks-its-invariant.kav) | A generic type's invariant is checked for each type the value is made with, on create and on change. | panic |
| 7.3, 2.9 | [a-generic-invariant-reads-a-number-parameter.kav](a-generic-invariant-reads-a-number-parameter.kav) | A generic type's invariant may read its number parameters, in both modes. | panic |
| 7.3, 2.12 | [a-generic-invariant-fails-under-try-and-in-decode.kav](a-generic-invariant-fails-under-try-and-in-decode.kav) | A generic type's invariant makes `try` fail and is a problem `json.decode` reports, as for any other type. | runs |
| 7.3 | [self-in-an-invariant-is-the-record.kav](self-in-an-invariant-is-the-record.kav) | `self` in an invariant is the record: a field it doesn't have is a compile error. | compile error |
| 7.5 | [contracts-must-be-pure.kav](contracts-must-be-pure.kav) | A contract must not use any capability. | compile error |
| 7.6 | [examples-pass.kav](examples-pass.kav) | `kavach test` runs every example, including `fails` examples. | kavach test |
| 7.6 | [wrong-example-fails-tests.kav](wrong-example-fails-tests.kav) | A false example makes `kavach test` fail. | kavach test |
| 7.6 | [wrong-method-example-fails-tests.kav](wrong-method-example-fails-tests.kav) | A false example on a method makes `kavach test` fail. | kavach test |
| 7.6 | [examples-see-a-frozen-clock.kav](examples-see-a-frozen-clock.kav) | An example sees the clock a generated case does, 2026-01-01 00:00 UTC, frozen. | kavach test |
| 7.6, 8.1 | [what-an-example-calls-is-not-in-its-functions-uses.kav](what-an-example-calls-is-not-in-its-functions-uses.kav) | What an example calls doesn't count toward its function's `uses`: a capability an example uses is refused at the example, and a contract may still call the function. | compile error |
| 7.6, 8.1 | [a-function-whose-example-calls-a-pure-function-stays-pure.kav](a-function-whose-example-calls-a-pure-function-stays-pure.kav) | A function whose example calls a function that uses nothing uses nothing itself, so a contract may call it. | runs |
| 7.7 | [a-result-that-always-breaks-an-ensure.kav](a-result-that-always-breaks-an-ensure.kav) | A known value a function returns that makes an `ensure` false is a compile error. | compile error |
| 7.7 | [a-result-the-compiler-cant-know-is-checked-when-it-runs.kav](a-result-the-compiler-cant-know-is-checked-when-it-runs.kav) | An `ensure` is checked at the run for what the compiler can't know; a known result that keeps it is no error. | panic |
| 7.7 | [a-call-that-always-breaks-a-require.kav](a-call-that-always-breaks-a-require.kav) | A call whose known arguments make a `require` false is a compile error: it would always panic. | compile error |
| 7.7 | [a-call-that-always-breaks-a-require-on-floats.kav](a-call-that-always-breaks-a-require-on-floats.kav) | A known float argument that makes a `require` false is a compile error too. | compile error |
| 7.7, 14.2 | [a-built-in-call-that-always-breaks-its-require.kav](a-built-in-call-that-always-breaks-its-require.kav) | A built-in whose `require` the runtime keeps is checked as a Kavach function's is: a known argument that breaks it, as `places` of -1 in `Decimal.round`, is a compile error. | compile error |
| 7.1, 7.2, 1.13 | [a-contract-reads-module-constants.kav](a-contract-reads-module-constants.kav) | A contract can read module constants, as every function in the file can. | panic |
| 7.2, 1.4 | [a-contract-cannot-read-a-name-of-the-body.kav](a-contract-cannot-read-a-name-of-the-body.kav) | A contract comes before the body, so it can't read a `let` or `const` the body declares: that name is unknown there. | compile error |
| 7.5, 3.9 | [a-contract-cannot-change-an-inout-parameter.kav](a-contract-cannot-change-an-inout-parameter.kav) | A contract must not change anything, not even an `inout` parameter that the body may change. | compile error |
| 7.5, 3.3 | [contracts-use-lambdas-over-parameters.kav](contracts-use-lambdas-over-parameters.kav) | A contract can use collection methods with a lambda or dot shorthand, and the lambda can read the function's parameters and `result`. | panic |
| 7.5, 3.4 | [contracts-call-only-function-values-that-use-nothing.kav](contracts-call-only-function-values-that-use-nothing.kav) | A contract may call a function value only when its type says it uses nothing (`uses ()`). | compile error |
| 7.5, 3.4 | [contracts-call-function-values-that-use-nothing.kav](contracts-call-function-values-that-use-nothing.kav) | A contract may call a function value whose type says it uses nothing (`uses ()`). | runs |
| 7.5 | [invariants-call-no-function-that-uses-capabilities.kav](invariants-call-no-function-that-uses-capabilities.kav) | An invariant may not call a function that uses a capability, even one whose `uses` is inferred. | compile error |
| 7.5, 2.8 | [contracts-call-no-interface-method-that-may-print.kav](contracts-call-no-interface-method-that-may-print.kav) | A contract may not call an interface's method that may use a capability, a default one included. | compile error |
| 7.7 | [a-standard-library-contract-checks-a-known-value.kav](a-standard-library-contract-checks-a-known-value.kav) | A standard library `require` broken by a value known while compiling is a compile error. | compile error |
| 7.7 | [a-standard-library-require-is-checked-whatever-it-calls.kav](a-standard-library-require-is-checked-whatever-it-calls.kav) | A standard library `require` is checked while compiling whatever it calls, when every argument it reads is known. | compile error |
| 7.7 | [a-left-out-literal-default-is-a-known-argument.kav](a-left-out-literal-default-is-a-known-argument.kav) | A literal default that a call leaves out is a known argument. | compile error |
| 7.7 | [a-method-call-that-always-breaks-a-require.kav](a-method-call-that-always-breaks-a-require.kav) | A call of a program's own method whose known arguments make a `require` false is a compile error, as for a function. | compile error |
| 7.7 | [a-known-call-breaks-a-require-of-two-parameters.kav](a-known-call-breaks-a-require-of-two-parameters.kav) | A call whose known arguments break a `require` that compares two parameters is a compile error. | compile error |
| 7.7 | [a-known-call-breaks-a-require-of-any-kind.kav](a-known-call-breaks-a-require-of-any-kind.kav) | A call whose known arguments break a `require` of the program's own is a compile error, whatever the `require` compares or calls. | compile error |
| 7.7, 7.3 | [known-fields-that-break-an-invariant-are-an-error.kav](known-fields-that-break-an-invariant-are-an-error.kav) | A record made or changed with known fields that break its `invariant` is a compile error; an invariant that reads an unknown field is checked while running. | compile error |
| 7.7, 7.3 | [a-broken-invariant-under-catch-is-no-compile-error.kav](a-broken-invariant-under-catch-is-no-compile-error.kav) | A record made under `try` or `catch` fails with an `InvariantError`, so known fields that break its invariant are no compile error there. | runs |
| 7.7, 2.1 | [known-text-that-does-not-fit-is-an-error.kav](known-text-that-does-not-fit-is-an-error.kav) | Text known while compiling that is longer than its `String<max: n>` is a compile error, joined and written in templates too. | compile error |
| 7.7, 2.2 | [an-index-past-a-known-let-list-is-an-error.kav](an-index-past-a-known-let-list-is-an-error.kav) | An index outside a `let` list whose length is known, counting its pushes and removals, is a compile error, and so is a push onto one known to be full. | compile error |
| 7.7 | [code-a-test-guards-is-no-certain-failure.kav](code-a-test-guards-is-no-certain-failure.kav) | What a test names is not known in the code the test decides about, nor after it when that code leaves, so code that never runs is no compile error. | runs |
| 7.7, 14.26, 14.22 | [a-known-argument-of-a-standard-method-is-checked.kav](a-known-argument-of-a-standard-method-is-checked.kav) | A standard method's `require` that known arguments break is a compile error, when the others aren't known too. | compile error |
| 7.7, 14.22 | [a-known-value-converted-for-a-standard-call-is-checked.kav](a-known-value-converted-for-a-standard-call-is-checked.kav) | A number converted to another type is a known argument too: a standard call that always breaks its `require` with it is a compile error. | compile error |
| 7.7 | [a-known-argument-is-read-through-a-default.kav](a-known-argument-is-read-through-a-default.kav) | A `require` that reads `n ?? 1`, or compares with `T(0)`, is checked for a known argument as one that reads `n` is. | compile error |
| 7.8 | [a-contract-inside-a-body-is-refused.kav](a-contract-inside-a-body-is-refused.kav) | A `require` or `ensure` inside a function's body is a compile error that says it goes in the signature. | compile error |
| 7.8 | [an-invariant-in-a-function-is-refused.kav](an-invariant-in-a-function-is-refused.kav) | An `invariant` in a function is a compile error that says it goes in a type's body. | compile error |
| 7.8 | [a-clause-out-of-order-around-a-contract-is-refused.kav](a-clause-out-of-order-around-a-contract-is-refused.kav) | A signature clause written after an `ensure` it must come before is a compile error. | compile error |
| 7.8 | [an-invariant-goes-after-the-fields.kav](an-invariant-goes-after-the-fields.kav) | An `invariant` written before one of its type's fields is a compile error. | compile error |
| 7.8 | [a-method-with-no-body-takes-no-contract.kav](a-method-with-no-body-takes-no-contract.kav) | A method an interface declares with no body takes no contract and no example, as nothing would check it. | compile error |
| 7.2, 3.3 | [an-ensures-lambda-reads-the-result.kav](an-ensures-lambda-reads-the-result.kav) | In a lambda inside an `ensure`, `result` is still the function's return value. | runs |
