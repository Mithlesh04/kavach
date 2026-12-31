# 5. Errors

Conformance tests for spec chapter [5. Errors](../../../docs/spec/05-errors.md). Format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 5 (introduction) | [errors-cannot-be-ignored.kav](errors-cannot-be-ignored.kav) | The result of a call that can fail must be handled with try, catch or match. | compile error |
| 5.1 | [fail-and-catch-default.kav](fail-and-catch-default.kav) | `fail` returns an error; `catch value` uses a default instead. | runs |
| 5.1 | [errors-can-be-any-type.kav](errors-can-be-any-type.kav) | A function can fail with an `Int` or a `Float`; `try`, `catch` and `main` treat it as any other error. | runs |
| 5.2 | [try-needs-a-matching-error-type.kav](try-needs-a-matching-error-type.kav) | `try` only works when the callee's error is part of the caller's error type. | compile error |
| 5.2 | [try-passes-errors-on.kav](try-passes-errors-on.kav) | `try` returns the error to the caller when a call fails. | runs |
| 5.2, 14.8 | [a-call-checked-while-compiling-needs-try.kav](a-call-checked-while-compiling-needs-try.kav) | A call whose type can fail needs `try` or `catch`, even when its written argument was checked while compiling. | compile error |
| 5.2, 2.1, 14.8 | [try-on-a-checked-pattern-does-not-warn.kav](try-on-a-checked-pattern-does-not-warn.kav) | `try` or `catch` on a call that can fail gets no warning when its argument was checked while compiling; on a conversion the compiler read, it gets one. | warning |
| 5.2, 5.3 | [a-change-with-a-needless-catch-is-made.kav](a-change-with-a-needless-catch-is-made.kav) | A method that changes a value and can't fail changes it under a `try` or a `catch` too: the two do nothing there, as the warning says. | runs |
| 5.3 | [catch-with-handler.kav](catch-with-handler.kav) | `catch e => { … }` runs code with the error and gives a value. | runs |
| 5.3 | [catch-handler-can-leave.kav](catch-handler-can-leave.kav) | A `catch` handler may leave instead of giving a value: `return` from the function, or `continue` and `break` in a loop. | runs |
| 5.3 | [a-calls-catch-handles-only-its-own-error.kav](a-calls-catch-handles-only-its-own-error.kav) | A call's `catch` handles only the call's own error: a `fail` or `try` in its arguments leaves the function. | runs |
| 5.5 | [main-error-exits-with-1.kav](main-error-exits-with-1.kav) | When main returns an error, the program exits with code 1. | exit 1 |
| 5.5 | [error-with-a-message.kav](error-with-a-message.kav) | `Error(message)` makes an error that is only its message; `main` returning it exits with code 1. | runs |
| 5.5 | [match-on-an-error-names-its-type.kav](match-on-an-error-names-its-type.kav) | A `match` on an `Error` names variants with their type and ends with `_`; an arm matches the error's type and variant, through any `context`. | runs |
| 5.5 | [match-on-an-error-needs-the-type-name.kav](match-on-an-error-needs-the-type-name.kav) | A variant pattern on an `Error` names its type: `NotFound(path)` alone is an error, since an `Error` belongs to no single type. | compile error |
| 5.5 | [match-on-an-error-needs-a-catch-all.kav](match-on-an-error-needs-a-catch-all.kav) | A `match` on an `Error` must have a `_` arm, since an `Error` can hold any type. | compile error |
| 5.6 | [checked-add.kav](checked-add.kav) | checked_add returns none on overflow. | runs |
| 5.6 | [checked-results-are-asked-each-round.kav](checked-results-are-asked-each-round.kav) | `x.checked_mul(y) ?? d` and `if let v = x.checked_sub(y)` give the result each time it fits and the fallback each time it doesn't. | runs |
| 5.6 | [checked-division-is-asked-each-round.kav](checked-division-is-asked-each-round.kav) | `x.checked_div(y) ?? d` and `if let v = x.checked_div(y)` give the quotient each time it fits, and the fallback for a division by zero or `MIN / -1`. | runs |
| 5.6 | [division-by-zero-panics.kav](division-by-zero-panics.kav) | Integer division by zero panics. | panic |
| 5.6 | [explicit-panic.kav](explicit-panic.kav) | panic("message") stops the task with that message. | panic |
| 5.6 | [index-out-of-range-panics.kav](index-out-of-range-panics.kav) | An out-of-range index panics. | panic |
| 5.6 | [loop-write-panics-at-its-index.kav](loop-write-panics-at-its-index.kav) | A write past a list's end panics when the loop reaches it, after the writes and output before it. | panic |
| 5.6 | [integer-overflow-panics.kav](integer-overflow-panics.kav) | Integer overflow is always checked and panics. | panic |
| 5.6 | [loop-overflow-panics-for-a-large-multiplier.kav](loop-overflow-panics-for-a-large-multiplier.kav) | Overflow in a loop panics for the values that overflow it, even where other values run without a check. | panic |
| 5.6 | [narrow-division-overflow-panics.kav](narrow-division-overflow-panics.kav) | Dividing a sized integer's smallest value by a constant -1 panics with an overflow, as any overflow does; `%` by -1 gives 0. | panic |
| 5.6 | [wrapping-add.kav](wrapping-add.kav) | wrapping_add wraps around instead of panicking. | runs |
| 5.6 | [panic-with-a-computed-message.kav](panic-with-a-computed-message.kav) | `panic(message)` may compute its message while the program runs. | panics |
| 5.7 | [error-context.kav](error-context.kav) | `context` adds text in front of a passed-on error's message. | runs |
| 5.8 | [panic-exits-with-101.kav](panic-exits-with-101.kav) | A panic in the main task exits with code 101. | panic |
| 5.2 | [built-in-methods-pass-a-functions-error-on.kav](built-in-methods-pass-a-functions-error-on.kav) | A built-in method given a function that can fail can fail with its error, stopping at the first; one handled inside can't fail. | runs |
| 5.2 | [a-method-stops-at-a-lambdas-first-error.kav](a-method-stops-at-a-lambdas-first-error.kav) | A built-in method given a lambda that can fail stops at its first error: no item after it is visited, and the call fails with that error. | runs |
| 5.2 | [try-deep-inside-an-argument.kav](try-deep-inside-an-argument.kav) | A call that fails keeps its error when an argument holds a `try` deeper inside: a function, a function value or a standard library call. | runs |
| 1.4, 5.3 | [an-unused-catch-name-warns.kav](an-unused-catch-name-warns.kav) | A `catch` name that is never used gets a warning; `_` or a name starting with `_` gets none. | warning |
| 5.3 | [a-catch-handler-changes-the-variables-around-it.kav](a-catch-handler-changes-the-variables-around-it.kav) | A `catch` handler is code of the function, not a lambda: it can change the variables around it, and a change made before it leaves with `continue` stays. | runs |
| 5.3, 1.4 | [a-catch-name-hides-an-outside-name.kav](a-catch-name-hides-an-outside-name.kav) | A `catch` name may reuse an outside name: it hides it inside the handler only, and the outside one is unchanged after it. | runs |
| 5.3, 1.4 | [a-catch-name-is-only-inside-its-handler.kav](a-catch-name-is-only-inside-its-handler.kav) | The name a `catch` gives the error belongs to its handler: using it after the handler is an unknown name. | compile error |
| 5.3, 5.4, 6.1 | [an-error-kept-from-a-handler-outlives-it.kav](an-error-kept-from-a-handler-outlives-it.kav) | An error bound to a name in a handler or a `match` arm can be kept after it, in an outside variable or list: it is a value like any other. | runs |
| 5.6 | [a-range-list-past-1-gb-panics.kav](a-range-list-past-1-gb-panics.kav) | A range made into a list of more numbers than 1 GB holds is a panic, `out of memory: a list of the N numbers of a range`, not a crash. | panic |
| 5.6 | [a-range-list-counts-8-bytes-an-int.kav](a-range-list-counts-8-bytes-an-int.kav) | The 1 GB a range's list may take counts each number at its own size, so one `Int` past 134,217,728 is a panic in both engines. | panic |
| 5.6 | [a-range-list-counts-16-bytes-a-128-bit-number.kav](a-range-list-counts-16-bytes-a-128-bit-number.kav) | The 1 GB a range's list may take counts a number wider than 64 bits at its width in whole 8-byte words, so one `Int<bits: 128>` past 67,108,864 is a panic in both engines. | panic |
| 5.6, 5.8 | [repeat-asking-past-1-gb-panics.kav](repeat-asking-past-1-gb-panics.kav) | Running out of memory is a panic: `repeat` asking for more than 1 GB of text stops the program with exit code 101. | panic |
| 5.6, 14.2 | [repeat-of-empty-text-asks-for-no-memory.kav](repeat-of-empty-text-asks-for-no-memory.kav) | Repeating empty text gives empty text, however many times: it asks for no memory, so it is not refused and ends at once. | runs |
| 5.3, 3.1 | [a-handler-may-return-a-call-that-gives-nothing.kav](a-handler-may-return-a-call-that-gives-nothing.kav) | In a function that gives nothing, a `catch` handler may end it with `return` of a call that gives nothing, such as `print`. | runs |
| 5.6 | [a-panic-in-the-library-points-at-the-call.kav](a-panic-in-the-library-points-at-the-call.kav) | A panic in the standard library's own code shows `at` the program's innermost call into the library. | panic |
| 5.6, 5.8 | [a-panic-in-the-library-shows-the-librarys-line.kav](a-panic-in-the-library-shows-the-librarys-line.kav) | Under the program's line, a panic in the standard library's code shows the library's line. | panic |
| 5.6 | [a-panic-lists-the-calls-that-led-to-it.kav](a-panic-lists-the-calls-that-led-to-it.kav) | Under a panic's place, `kavach run` prints the place of each call that led there, innermost first, and never a value. | panic |
| 5.6, 2.22 | [a-panic-lists-the-reading-of-a-stream.kav](a-panic-lists-the-reading-of-a-stream.kav) | A panic in a step of a kept stream lists the lines that led there: the step's, the line of each stream that reads it, and the line that reads the last one. | panic |
| 5.6 | [a-deep-recursions-panic-leaves-out-the-middle.kav](a-deep-recursions-panic-leaves-out-the-middle.kav) | Of more than 20 calls that led to a panic, the 10 innermost and the 10 outermost are printed, with how many were left out. | panic |
| 5.6 | [a-panic-lists-calls-the-compiler-joined.kav](a-panic-lists-calls-the-compiler-joined.kav) | The calls a panic lists are the calls written: those the compiler put into their callers too, and a call of a function value once. | panic |
| 5.6, 7.1 | [a-library-require-points-at-the-call.kav](a-library-require-points-at-the-call.kav) | A failed `require` of a standard library function shows `at` the program's call. | panic |
| 5.9, 10.11 | [watch-nan-names-the-operator/](watch-nan-names-the-operator/src/main.kav) | With `[run] watch_nan = true`, a float operator of the program that gives `NaN` panics, naming the operation and its operands. | panic |
| 5.9 | [watch-nan-names-the-math-function/](watch-nan-names-the-math-function/src/main.kav) | With `[run] watch_nan = true`, a `std.math` function of floats that gives `NaN` panics, naming the function and its argument. | panic |
| 5.9, 14.5 | [watch-nan-sees-fma/](watch-nan-sees-fma/src/main.kav) | With `[run] watch_nan = true`, a `math.fma(a, b, c)` that gives `NaN` panics, naming the call and its three operands. | panic |
| 5.9, 14.5 | [watch-nan-sees-round-to-places/](watch-nan-sees-round-to-places/src/main.kav) | With `[run] watch_nan = true`, a `math.round(x, places)` that gives `NaN` panics, naming the call and its places. | panic |
| 5.9 | [nan-goes-on-without-the-watch.kav](nan-goes-on-without-the-watch.kav) | Without the NaN watch, a float operation with no answer gives `NaN` and the program goes on. | runs |
| 5.6, 9.1 | [a-task-contains-a-panic.kav](a-task-contains-a-panic.kav) | A panic in a spawned task stops only that task: `.wait()` gives it as an `Error`, so the rest goes on. | runs |
| 5.10 | [a-range-list-past-1-gb-can-be-caught.kav](a-range-list-past-1-gb-can-be-caught.kav) | A range's `to_list()` past 1 GB fails with a `MemoryError` that `catch` handles, instead of panicking. | runs |
| 5.10 | [a-memory-error-names-the-chain-that-needs-no-list.kav](a-memory-error-names-the-chain-that-needs-no-list.kav) | The `MemoryError` of a range's `to_list()` past 1 GB names the chain that reads the range with no list. | runs |
| 5.10 | [try-passes-a-memory-error-on.kav](try-passes-a-memory-error-on.kav) | `try` passes a `MemoryError` on to the caller, as any other error. | runs |
| 5.10 | [an-unhandled-memory-error-is-a-panic.kav](an-unhandled-memory-error-is-a-panic.kav) | A call whose only error is `MemoryError` may be left unhandled; when it fails there, the program panics with the error's message. | panic |
| 5.10 | [only-a-memory-error-may-go-unhandled.kav](only-a-memory-error-may-go-unhandled.kav) | A call that can fail with an error other than `MemoryError` must still be handled. | compile error |
| 5.10 | [a-method-on-an-unhandled-memory-error-call-knows-its-type.kav](a-method-on-an-unhandled-memory-error-call-knows-its-type.kav) | A call whose only error is `MemoryError`, left unhandled, gives its value, and a method called on it knows the value's type arguments. | runs |
| 5.10 | [methods-work-on-an-unhandled-memory-error-calls-value.kav](methods-work-on-an-unhandled-memory-error-calls-value.kav) | A call whose only error is `MemoryError`, left unhandled, gives a value that every method of its type works on, as it does on any other value of that type. | runs |
| 5.10, 14.2 | [repeat-past-1-gb-can-be-caught.kav](repeat-past-1-gb-can-be-caught.kav) | `repeat` asking for more than 1 GB of text fails with a `MemoryError` that `catch` handles, instead of panicking. | runs |
| 5.10 | [a-wide-range-list-past-1-gb-can-be-caught.kav](a-wide-range-list-past-1-gb-can-be-caught.kav) | A range of numbers wider than 64 bits made into a list past 1 GB fails with a `MemoryError` that `catch` handles, as a range of `Int`s does. | runs |
| 5.1 | [an-errors-message-is-as-print-shows-it.kav](an-errors-message-is-as-print-shows-it.kav) | An error with fields gives its message as `print` shows it. | runs |
| 5.8 | [an-error-trace-names-each-try.kav](an-error-trace-names-each-try.kav) | `kavach run` and `kavach run --native` print an error `main` returns with an `  at <file>:<line>` line for each `try` it passed, innermost first. | runs |
| 5.8 | [an-error-trace-keeps-its-context.kav](an-error-trace-keeps-its-context.kav) | A `try` with `context` keeps the error's trace. | runs |
| 5.8 | [a-catch-ends-an-error-trace.kav](a-catch-ends-an-error-trace.kav) | A `catch` that handles an error ends its trace. | runs |
| 5.3 | [a-handler-that-can-fail-needs-its-own.kav](a-handler-that-can-fail-needs-its-own.kav) | A `catch` handler that can fail needs a handler of its own: the `catch` it stands in handles only the first call's error. | compile error |
| 5.3, 1.8 | [catch-groups-to-the-right.kav](catch-groups-to-the-right.kav) | `a catch b catch c` is `a catch (b catch c)`: if `a` fails, `b` is tried, and if `b` fails, `c` is the value. | runs |
| 5.3, 1.8 | [a-chain-of-catches-names-leaves-and-nests.kav](a-chain-of-catches-names-leaves-and-nests.kav) | In a chain of `catch`es each handler may name its error, leave, or fail on, and the chain works with every operator, in arguments and in text. | runs |
| 5.3, 2.7 | [a-chain-of-catches-may-end-in-none.kav](a-chain-of-catches-may-end-in-none.kav) | A chain of `catch`es that ends in `none` is an optional. | runs |
| 5.3 | [a-catch-that-gives-none-is-an-optional.kav](a-catch-that-gives-none-is-an-optional.kav) | A `catch` whose handler gives `none` makes the whole optional. | runs |
| 5.3, 2.7 | [a-catch-handler-gives-none-for-some-errors.kav](a-catch-handler-gives-none-for-some-errors.kav) | A `catch` handler with a branch that gives `none` makes the whole optional; its other branches give values. | runs |
| 5.3, 2.15 | [a-handler-that-leaves-beside-an-interface-value.kav](a-handler-that-leaves-beside-an-interface-value.kav) | A `catch` whose handler leaves with `return` gives the call's interface value when it doesn't fail. | runs |
| 5.7 | [an-empty-context-adds-nothing.kav](an-empty-context-adds-nothing.kav) | `context` with empty text leaves the error's message as it was. | runs |
| 5.1 | [an-error-type-follows-the-bang.kav](an-error-type-follows-the-bang.kav) | A `!` in a signature has the type of the errors after it: with none, one compile error at the `!` shows `! Error`. | compile error |
| 5.2, 2.6 | [try-passes-an-error-into-a-union-of-errors.kav](try-passes-an-error-into-a-union-of-errors.kav) | `try` passes an error on into a union of error types it is a member of, where a `match` on its type finds it, and `fail` gives such a union too. | runs |
| 5.5, 5.2, 2.6 | [an-error-from-a-union-is-still-its-member.kav](an-error-from-a-union-is-still-its-member.kav) | An error of a union of error types that became an `Error`, by `try`, by `fail` or in a task, matches as the member it was. | runs |
| 5.7, 5.3, 5.4 | [an-errors-name-holds-the-original-error.kav](an-errors-name-holds-the-original-error.kav) | The name a `catch` or a `match` gives an error with a `context` shows the context where it is printed or failed again, and is the original error where it is used as a value of its own type. | runs |
| 5.2, 2.6 | [a-variant-with-an-error-types-name-does-not-take-it.kav](a-variant-with-an-error-types-name-does-not-take-it.kav) | A variant whose name is an error type's is not that type: `try` can't pass such an error on into its union. | compile error |
| 5.1 | [an-error-is-never-none.kav](an-error-is-never-none.kav) | An error is always a value: an optional error type, `fail none` and `fail` of a value that may be `none` are compile errors, through a type parameter too. | compile error |
| 5.1, 5.3, 13.6 | [other-languages-forms-of-failing.kav](other-languages-forms-of-failing.kav) | `throws`, `catch (err) { … }` and `… else { … }` after a call are refused, each with Kavach's form. | compile error |
| 5.1, 13.6 | [a-result-type-is-an-error-type.kav](a-result-type-is-an-error-type.kav) | Kavach has no `Result`, `Ok`, `Err` or `unwrap`: each error says what to write, once. | compile error |
| 5.5 | [an-error-has-no-message-field.kav](an-error-has-no-message-field.kav) | `e.message` on an `Error` is a compile error that says the error is its message. | compile error |
