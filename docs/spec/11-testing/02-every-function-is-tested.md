# 11.2 Every function is tested

For each function, `kavach test` (which never calls `main`: it is the program's start, not a function to test):

1. generates arguments of the parameter types (11.3),
2. keeps only arguments that satisfy every `require` (one whose own expression panics, as `a + b` in `require a + b >= 0` does when it overflows, isn't satisfied),
3. calls the function, with capabilities faked (11.5),
4. checks the result.

A run **fails** when:

- an `ensure` is false,
- an invariant is broken,
- the function panics (index out of range, overflow, division by zero, failed contract of a function it calls).

A case that runs past its time budget (11.9) without panicking is **not** a failure: the input may simply ask for much work, as a shape of a million numbers does. The report lists the function as **too slow for the budget**, with that input, and its generated cases stop there; the input isn't shrunk. So is a case that asks for more memory than Kavach makes in one go (5.6), as a list of every number below the largest `Int`: it is listed as **too big for one go**. Every other panic is a failure, running out of stack (3.8) too. Shrinking a failure (11.4) stops, too, at the first smaller input that is too slow or too big, and shows the smallest found until then.

Returning a declared error is **not** a failure. Errors are values (chapter 5), so `! BankError` means `InsufficientFunds` is an expected result.

```kavach
pub fn withdraw(account: Account, amount: Decimal) -> Account ! BankError
    require amount > 0
    ensure result.balance == account.balance - amount
{ … }
```

With no test file, `kavach test` checks `withdraw` with zero balances, huge amounts, amounts with many decimal places and amounts equal to the balance. It confirms the result always satisfies the `ensure` and the `Account` invariant.

A function with no contract and no example is still checked: it must not panic for any input. The report lists it as **weakly tested** (11.7).

**Generic code is tested with built-in types.** A generic function, or a method of a generic type, is checked with built-in types put in for its type parameters. Each parameter takes the first two types, in the order `Int`, `String`, `Float`, `Float32`, `Bool`, `Decimal`, `Char`, that meet all its bounds, a method's `where` bounds too (2.9): `Int` and `String` with no bound or with `Comparable`, `Float` and `Float32` with `Floating`, `Int` and `Bool` with a bit operator's interface, and with an interface of the program's own, the built-in types the program extends with it (`extend Int: Describe`, 2.8). A parameter with `Number` or an arithmetic operator's interface (2.16) tries the floats first, so it takes `Float` and `Float32`: whole-number overflow comes with the type put in, not with the generic code, and an `Int` would report it as the code's bug. It takes `Int` only when its bounds need a whole number, as `T: Number, BitAnd` does. The first filling gives every parameter its first type, the second its second. Each filling is checked as a function of its own, named with its types, and its found cases are saved under that name (11.4):

```kavach
fn clamp<T: Comparable>(x: T, lo: T, hi: T) -> T
    require lo <= hi
    ensure lo <= result and result <= hi
{ … }

fn total<T: Number>(items: [T]) -> T { … }
```

```
✓ clamp<Int>  200 cases
✓ clamp<String>  200 cases
✓ total<Float>  200 cases
✓ total<Float32>  200 cases
```

A method of a generic type is named with the type's: `Pair<Int>.sum`.

Some functions get no generated arguments. The report lists each as **not generated**, with the reason:

- a generic function, or a method of a generic type, with a type parameter no built-in type meets, as one bounded by an interface of the program's own that no built-in type implements, or with a number parameter (2.9);
- a parameter whose values can't be generated, such as a record holding a `Shared`, unless its type has a `Sample` (11.3), or a type that holds something open (it implements `Drop`), such as an `AppWindow`, a `Frame`, a `FileWriter` or a program's own: only the functions that open it make one, so a made-up one would name nothing, and its `drop` would let go of what was never held;
- a capability with no fake yet (11.5);
- a hook (3.11), a function that calls one too: what it keeps belongs to the place it is called from, and it may need a value its caller provides, such as a UI component's app, so a generated call alone checks nothing. Its `test` blocks check it;
- a C function (10.7), or a function a generated case found reaching C or raw memory (`alloc`, `*p`, 6.4): they run only in native code, and generated values are made in the interpreter. Such a function is checked by its examples and `test` blocks, which run in native code.

**Tests that reach C run in native code.** An `example` or a `test` block that reaches C or raw memory, directly or through the functions it calls, can't run in the interpreter. `kavach test` finds them as it runs them: each stops at its first C call. It then builds all of them as one native program, as `kavach build` builds (10.9), and runs each test in a process of its own, so a panic, or a crash inside C, stops only that test. Their results join the report in their places, with the same lines and the same counts:

```kavach
extern c "m" {
    fn erf(x: Float) -> Float
}

fn error_function(x: Float) -> Float
    example error_function(0.0) == 0.0     // checked in native code
{
    unsafe { erf(x) }
}

test "erf is odd" {
    assert error_function(-1.0).near(-error_function(1.0))
}
```

```
✓ error_function: example error_function(0.0) == 0.0
✓ test "erf is odd"
2 passed, 0 failed
```

- Native code has seven of the fakes of 11.5 so far, each giving the same values as the interpreter's, from one shared implementation:
  - `Env`, for a `test` block given `with Env = fake`, and the empty environment of one that says nothing of it (11.8). Neither reads a real variable.
  - `Clock`, for a `test` block given `with Clock = fake`, and for every `example`, whose clock is frozen at the same start (7.6). It starts at 2026-01-01 00:00 UTC, and `sleep`, `sleep_ns` and the rounds of `every` move it on at once. `time.local_zone()` is `UTC` (14.4).
  - `Fs`, for a `test` block given `with Fs = fake` (11.8): the interpreter's file system in memory, empty at the start and never full. Every file call goes to it: reading and writing whole files, `lines`, `chunks`, `map` (a copy of the part), `open`, `create_writer`, listing, folders, `info`, renaming, copying and removing. `watch` gives no changes, as the fake files change only by the test's own calls, and `app.dir` gives a path under `/fake/` and makes no folder (14.30). It never touches a real file.
  - `Net`, for a `test` block given `with Net = fake` (11.8): the interpreter's fake network. A `connect` or `connect_tls` fails with the same `NetError`, or reaches the same fake server, which answers what the test wrote once, with HTTP to an HTTP request; `listen`, `bind` and `connect_quic` fail. Nothing goes on the network.
  - `Window` and `Input`, for every `test` block, as the machine's devices are never reached (11.8): the interpreter's windows in memory, with the events, frames and tray clicks the test scripted, and the pads its pad events move. `kavach test` works the script out in the interpreter and hands it to the native test. Screens on its windows draw nothing, though a draw's indices are still checked; canvases are real. Dialogs cancel, and no tray icon or notification is shown.
  - `Random`, always, as in the interpreter: each test draws from the seed made from the run's seed and its name, and each task it spawns from a generator of its own (11.5), so a test gives the same numbers in both engines.

  A native test's output is captured, as the interpreter's is, but nothing else real may be reached. So a test that reaches C and uses any other capability but `Console`, directly or through calls, or that is given the fake of another with `with`, isn't run. (A capability the program declares, given an implementation with `with Payments = FakePayments()`, 11.8, is no such one: the test runs, and the implementation answers its calls.) The report lists it as **not run**, with the reason, and it doesn't fail `kavach test`: `needs the Audio fake, which native code doesn't have yet`. A test with `with Env = real` runs, and reads the real environment (11.8). A test that would reach the real `Fs`, `Net` or clock isn't run either; the reason says to give it `with Fs = fake`, `with Net = fake` or `with Clock = fake`. A test that calls `time.freeze` (14.4) runs: from the freeze on, its clock is fake, as in the interpreter, so it may read the clock and sleep. A test that reaches C and uses `Ai` isn't run either (`needs the Ai fake, which native code doesn't have yet`), unless it says `with Ai = real` and the run has `--real-ai` (11.8): then its `ask`s in native code reach the real model. As native code runs it from its start, what it asked before it reached C is asked twice. In any other native test an `ask` sends nothing: it stops the test with a panic, `a test never calls a real model`.
- When native code can't be built here, because there is no linker or C compiler (10.9) or the native compiler doesn't support something the program uses yet, each of these tests is listed as **not run**, with why:

  ```
    not run: error_function: example error_function(0.0) == 0.0: reaches C or raw memory, and native code can't be built here: can't find the linker `cc`, …
  ```
- A native test that runs past sixty times `time_budget` is stopped, and fails (11.9).

When no generated input meets a function's `require`, its `example`s are what checks it. The report says "checked by its examples only", or warns when it has none.
