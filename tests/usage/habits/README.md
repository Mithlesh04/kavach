# habits

What people used to other languages write in Kavach, and Kavach's way. One folder per language people come from. Each `misuse` case is code a developer from that language really writes; the compiler refuses it, or warns, with the code spec [13.6](../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common snippet from that language, written in Kavach.

A habit gets a case only where the spec, or a conformance test, says how Kavach refuses it. Habits the spec doesn't settle yet are under [Open questions](#open-questions), not guessed. A habit that is already a conformance test or another group's usage case is linked from the language's README, not copied.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [python](python/README.md) | misuse, recipes | 12 (7 table rows) | `None`, `True`, truthiness, `append`, f-strings, `*args`, references that are copies |
| [javascript](javascript/README.md) | misuse, recipes | 14 (11 table rows) | `var`, `null`, `undefined`, `.length`, `console.log`, `\|\|`, `"text" + n`, `slice`, `;`, changes inside `forEach` |
| [typescript](typescript/README.md) | misuse, recipes | 7 (5 table rows) | `number`, `string`, `boolean`, `T \| null`, string-literal unions, generics |
| [rust](rust/README.md) | misuse, recipes | 8 (6 table rows) | `let mut`, `i32`, `None`, `.iter()`, `skip`, `Option`, `?` |
| [go](go/README.md) | misuse, recipes | 9 (6 table rows) | `nil`, `fmt.Println`, `append`, `var`, `float64`, `range`, `err != nil`, goroutines |
| [java](java/README.md) | misuse, recipes | 12 (6 table rows) | `"Total: " + n`, `size()`, `equals`, `return null`, overloading, a changed parameter, classes |
| [csharp](csharp/README.md) | misuse, recipes | 8 (5 table rows) | `var`, `null`, `.Count`, `ToUpper()`, overloading for a default, LINQ |
| [cpp](cpp/README.md) | misuse, recipes | 8 (5 table rows) | `printf`, `NULL`, `push_back`, `;`, `float`, reference parameters |
| [swift](swift/README.md) | misuse, recipes | 8 (5 table rows) | `var`, `nil`, `.isEmpty`, `Double`, `"""`, enums with values |
| [kotlin](kotlin/README.md) | misuse, recipes | 10 (8 table rows) | `println`, `.size`, `!= null`, `Long`, `take`, `listOf`, `when`, `?:` |

The `Item:` of a case is `habits.<language>`. Every table has the same shape: a line before, the habit's line, the line after, and `fix` puts the Kavach line in its place.

## Which code a habit gets

| Habit | Code | Spec |
|---|---|---|
| `var`, `let mut`, `null`, `nil`, `None`, `undefined`, `NULL`, `&&`, `\|\|`, `!`, `;`, `f"…"`, `r"…"`, `"""`, overloading, `slice`, `take`, `skip`, `reverse` | `not-kavach` | 1.1, 1.4, 1.7, 1.8, 2.7, 2.19 |
| A name Kavach doesn't have: `console`, `fmt`, `println`, `printf`, `True`, `number`, `int`, `i32`, `Double` | `unknown-name` | 1.4 |
| A field or method a type doesn't have: `.length`, `.Count`, `.size()`, `append`, `strip`, `ToUpper()` | `no-field`, `no-method` | 2.2, 14.2 |
| A condition that isn't a `Bool`; `"text" + number` | `type-mismatch` | 4.1, 1.8 |
| Separate values for one list parameter | `arguments` | 3.1 |
| A parameter changed as if it were a reference | `cannot-change` | 3.9, 6.1 |
| `"\t"` or `"{name}"` in quotes; a change inside a lambda | a warning, `check` | 1.7, 3.3 |

## Open questions

The spec doesn't yet say how Kavach refuses these habits, or with which code. Each has a proposed answer; cases wait for the decision.

- **`++` and `--`** (1.8): proposed `not-kavach`, "write `count += 1`".
- **`cond ? a : b`** (4.1): proposed `not-kavach`, "`if` is an expression: `if cond { a } else { b }`".
- **`switch` and `case`, Kotlin's `when`** (4.3): proposed `not-kavach`, "write `match`".
- **`for (let i = 0; i < n; i++)`** (4.4): proposed `not-kavach`, "write `for i in 0..n`".
- **`throw`, `raise`, `try { … } catch (e) { … }`, `except`** (5): Kavach has no exceptions, but the spec gives no error for these words. Proposed `not-kavach`, "`fail` gives an error back; `catch` follows the call".
- **`async fn` and `await x`** (9): the spec says there is no `async`/`await`, but not what writing them gives. Proposed `not-kavach`, "any function can wait; start a task with `spawn` and read it with `.wait()`".
- **`class`, `extends`, Rust's `impl … for`, and `type Dog: Animal` with a record `Animal`** (2.8): proposed `not-kavach`, "Kavach has no inheritance: make `Animal` an interface, or give `Dog` a field of it". The compiler already gives this for `type Dog: Animal`; the spec doesn't say so.
- **`public` and `private`** (10.1): proposed `not-kavach`, "`pub` marks what other modules see; the rest is private".
- **`import x from "y"`, `import "fmt"`, `from x import y`, `#include`, `using`** (10): proposed `not-kavach`, "write `use std.x`".
- **Other languages' print calls** (1.10): `System.out.println` and `Console.WriteLine` start with capability names (8.1), so today's code is unclear, and the spec doesn't say how `println!` and `std::cout <<` are read. Proposed `not-kavach`, "write `print`", for these and for `console.log`, `fmt.Println`, `println` and `printf`, whose cases here say `unknown-name` today.
- **`===` and `!==`** (1.8): the compiler refuses them with `not-kavach`; 1.8 doesn't list them. Proposed: add them beside `&&`, `||` and `!`.
- **`str(x)`, `int(x)`, `float(x)`, `sorted(xs)`, `reversed(xs)`, `abs(x)`, `min(a, b)`** (13.6): the compiler refuses them with `not-kavach`; the spec names only `len(xs)`. Proposed: list them in 13.6.
- **Other languages' method names** (14.2): 14.2 says `includes`, `some`, `every` and `forEach` are compile errors that name Kavach's, but gives no code. The compiler gives `no-method`; the cases in `list/` say `not-kavach`; this group says `no-method` and `no-field` for names 14.2 doesn't list (`append`, `length`, `size`). Proposed: `not-kavach` when the message names Kavach's method, `no-method` otherwise, and one rule for all the cases.
- **`"Hello $name"` (Kotlin), `"\(name)"` (Swift) and `` `${name}` `` (JavaScript)** (1.7): they print their characters with no warning, and the last prints a `$` before the value. Proposed: the warning `"{name}"` gets.
- **`if x = 4` and Rust's `0..`** (4.1, 1.8): the spec makes them compile errors but gives no code; the compiler says `syntax`. Proposed: name the code in the spec.
- **Go's `:=`, Python's `def` and `elif`, Go's `func`, Kotlin's `fun` and `val`, Rust's `::` and `vec![…]`**: no rule. Proposed `not-kavach` with the Kavach word.
- **A number type's range: `Int.max`, Kotlin's `Int.MAX_VALUE`, Java's `Integer.MAX_VALUE`**: already an open question in [chapter 2](../../../docs/spec/02-types/README.md).
