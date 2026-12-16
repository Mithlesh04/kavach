# tools/fuzz (`kavach-fuzz`)

Differential fuzzing of Kavach's three engines: the interpreter, Cranelift and LLVM (Phase 2, "Security, proven, not promised", in the [to-do](../../docs/vision/todo.md)). It is for the Kavach repository only, not a command of `kavach`.

It generates small, well-typed programs from the language's types, the way Csmith does for C: functions over `Int`, `Int8`, `Int32`, `UInt8`, `Float`, `Bool`, `String` and `[Int]`, with the operators, conversions and methods that overflow or panic near the edges of their types, whole numbers written beside a `Float` or given as one (spec 2.1), `if` and `match` values, templates, lambdas, `for` and `while` loops, `break`, `continue` and early `return`. Every program ends: a function calls only the functions before it, loops run over short known ranges, and a cost budget keeps each run short. The same seed always gives the same program.

Each program runs with `kavach run`, and as executables built by `kavach build` with `KAVACH_BACKEND=cranelift` and with LLVM. The output, the exit code and the panic's message and line must be the same in all three, as in the native suite (`tools/cli/tests/native.rs`). A program whose runs differ, or whose build crashes, is kept in `<out>/found/`, with a smaller program that still differs the same way.

```
cargo build -p kavach-cli -p kavach-fuzz
target/debug/kavach-fuzz run --seed 7 --minutes 60 --jobs 32 --out fuzz-out
target/debug/kavach-fuzz gen 7 1234          # case 1234 of seed 7
target/debug/kavach-fuzz check case.kav      # one program, three engines
target/debug/kavach-fuzz shrink case.kav     # and its smaller form
```

`run` takes `--cases N` or `--minutes N`, `--jobs N` (all cores by default) and `--kavach PATH` (by default, the `kavach` beside `kavach-fuzz`). It prints how many cases were the same, how many differ, and why the rest weren't compared: refused by the checker, not supported by native code yet, or out of time (60 seconds an engine). LLVM leaving a program to Cranelift counts as not supported. Exit code 1 means something differs.

A difference found becomes a conformance test with its fix, or a to-do line when the fix is large (AGENTS.md section 5).

## The checker's soundness: `refuse`

`refuse` looks for programs the type checker accepts but should refuse (to-do step 1, item 1; [checker-review.md](../../docs/architecture/checker-review.md)). It takes a generated program and puts one statement with a mistake at a place the program has a statement, inside its loops, branches and functions, with values made from the names in scope there. Beside it, it makes the mistake's twin: the same statement written right. The mistakes, in several forms each:

| Kind | Mistake | Code (spec 13.6) |
|---|---|---|
| `type` | A value of the wrong type: an argument, a typed `const`, an assignment, a `return`, `push`, a method's argument, a condition, a lambda's result | `type-mismatch` |
| `private` | Another module's private field read, written, set with `with`, or the record made or decoded there (spec 10.1) | `private` |
| `pub-read` | Another module's `pub(read)` field assigned, changed in place, passed `inout`, set with `with`, or the record made or decoded there (10.1) | `private` |
| `capability` | `Random` used in a function that may not use it: directly, through a call, an inferred `uses`, a function value, a lambda, a field's default, an interface or a type bound (8.1) | `capability` |
| `secret` | A secret flowing to `print`, `debug` or a parameter that isn't secret, through methods, lists, tuples, branches, variables, lambdas and loops (8.7) | `secret` |
| `ending` | A path of a function, a method, a lambda or a value's block that comes to its end without a value: an `if` with no `else`, a loop that can end, a `const` or nothing at all, nested in `if`, `if let`, `match` and `arena` (4.1) | `no-value`, `type-mismatch` |
| `self` | A method that changes `self`: its fields, items, entries and nested parts, by assignment, a changing method or `inout` (2.5) | `cannot-change` |
| `variant` | A variant of the wrong union, of none, with a wrong field, or without its union's name (2.6) | `type-mismatch`, `variant`, `unknown-name`, `arguments` |
| `number` | Two number types mixed with no conversion: an `Int` variable, or what arithmetic gives, beside a `Float` or given as one; a `Decimal` with a `Float`; a `let` whose number type a later line would decide; a whole number a `Float` can't hold (1.7, 2.1) | `type-mismatch` |

The checker is run in the process. It must accept the twin, and refuse the mistake with the kind's code and no other; then `kavach run` must refuse it too and print nothing, so the interpreter never runs a program the checker refused. A mutant that breaks one of these is kept in `<out>/refused/`: what was found, and both programs as projects.

```
target/debug/kavach-fuzz refuse --seed 1 --minutes 60 --jobs 32 --out fuzz-out
target/debug/kavach-fuzz mutant 1 1234        # mutant 1234 of seed 1, its twin and their messages
```

It prints how many mutants were refused as they must be, how many it skipped (a program with no place for the mistake, or refused itself for arithmetic that always panics), and each problem: `ACCEPTED` (a hole in the checker), `wrong code`, `twin refused` (the checker refuses what it should accept), and `RAN`. Exit code 1 means a problem was found. The unit test `the_checker_refuses_each_mistake_and_accepts_its_twin` tries 240 mutants on every `cargo test`.

| File | Job |
|---|---|
| `src/main.rs` | The commands, the workers and the summary |
| `src/program.rs` | Programs, functions and statements; the cost budget |
| `src/expr.rs` | Expressions of a given type |
| `src/engines.rs` | Running the three engines with a time limit, and comparing them |
| `src/shrink.rs` | Making a program that differs smaller |
| `src/mutate.rs` | `refuse`'s mutants: a mistake put at a place a statement starts, its twin, and the declarations both need |
| `src/forms.rs` | The forms of the type, private field, `pub(read)` and variant mistakes |
| `src/body_forms.rs` | The forms of the ending and `self` mistakes, in functions of their own |
| `src/flow_forms.rs` | The forms of the capability and secret mistakes |
| `src/number_forms.rs` | The forms of the number mistakes |
| `src/refuse.rs` | Judging one mutant: the checker in the process, then `kavach run` |
| `src/rng.rs` | The seeded generator |
| `src/tests.rs` | The generator's own tests: same seed, same program; the programs pass the checker; mutants are refused and their twins accepted |
