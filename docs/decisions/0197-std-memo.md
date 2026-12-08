# 0197. std.memo: functions compared as the same value, only there

- **Status:** Accepted (a maintainer's choice, 2026-12-08)
- **Date:** 2026-12-08
- **Changes:** spec 14.37 (new), 1.8 (a named exception to "functions can't be compared"), 14.1

## Context

The native UI framework a maintainer plans asks for a memo (to-do step 7 item 2, ask 29): skip drawing a part of the screen whose props didn't change. A maintainer settled on `memo(props, f)` in the framework's package, comparing props with `==`.

A probe (2026-12-08, T-UI-30) wrote it in plain Kavach: a generic `Memo<P, R>` keeping the last props and result in a `Shared`. It works for props without functions. But props usually hold functions: a button's `on_click`. Spec 1.8 makes `==` on a value that holds a function a compile error, and the generic case is now refused too, at the place the type is given a function-holding type. So no package can write a memo that takes such props.

A maintainer chose (2026-12-08) that a memo compares a function in the props by being the very same function value, that this holds inside the memo only, and that `==` on functions stays refused for everyone else. A lambda made again counts as changed.

## Decision

- **`std.memo`**, written in Kavach (`stdlib/memo/memo.kav`): `memo.new(f)` gives a `Memo<P, R>`, and `m.call(props)` gives the kept result when the props are the same as last time, or runs `f` and keeps its result (spec 14.37).
- **One exception to 1.8, named and limited.** Inside the module `std.memo`, and nowhere else, `==` on a value that holds a function compiles, and compares each function inside as the same function value: a copy of one function value is the same, and so is the same function keeping no values (a named function named again, or a lambda that uses no variable and no `self`, made again from the same place). A lambda that keeps values, made again, is new, even when the values are equal. Everything else is compared as `==` always compares it. The checker allows it by the module's name; a program, a package or another standard module still gets the compile error.
- **This refines the maintainer's 2026-12-08 choice** ("a lambda made fresh each render counts as changed") for lambdas that keep nothing, for a maintainer's review. Such a lambda can't call stale state, so taking it as unchanged is safe. A lambda that keeps values, made again, stays new. It also makes both engines agree on a named function: native code wraps it in a new closure each time it is named.
- **No new operation in the runtime.** Native code compares two function values by their address, or, when neither keeps a value, by their code (`runtime/native/src/equality.rs`; a closure of one slot). The interpreter compared two lambdas as never equal; it now compares them by the value they point to, or by their body when neither keeps a value, so both engines give the same answer. A program can't see the change: everywhere else such a comparison doesn't compile.

## Consequences

- A UI framework writes its `memo(props, f)` on `std.memo`, and props may hold callbacks.
- A callback made fresh on every draw defeats the memo, as in React without `useCallback`. A framework that wants hits keeps its callbacks in a value that lives across draws.
- 1.8's rule has one exception, which the spec names in both places.

Measured with the probe (2026-12-08, one task, a release build of `kavach`; `kavach run --native` and `kavach run`; this machine has 24 logical processors), per call:

| Case | Native | Interpreter |
|---|---|---|
| Hit, the same copy of the props | 26 ns | 5.2 µs |
| Hit, equal props built anew (a list of 200 strings compared) | 10.8 µs | 14.7 µs |
| No memo: the function run each time | 69 ns | 6.3 µs |

A hit on the same copy costs about one pointer comparison (decision 0039). A hit on props built anew pays for comparing them deeply, so a framework should pass props on as they are rather than rebuild them.

## Alternatives considered

- **A built-in `Memo` in the core language, as `Shared` is.** The same behaviour, but new work in the checker, the interpreter, KIR and native code, for what 25 lines of Kavach do.
- **A comparison any code may call, such as `same(a, b)`.** It would undo 1.8 for everyone: programs would compare functions and get answers that change as the compiler merges or copies functions.
- **Refusing props that hold functions.** Then a memo could skip almost no part of a UI, since most parts take a callback.
- **Comparing props by address only, as React's default `memo` does.** Equal props built anew would always miss, and Kavach's values are values: equal ones should be the same props.
