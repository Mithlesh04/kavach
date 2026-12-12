# habits

What people used to other languages write in Kavach, and Kavach's way. One folder per language people come from. Each `misuse` case is code a developer from that language really writes; the compiler refuses it, or warns, with the code spec [13.6](../../../docs/spec/13-ai-tooling.md#136-errors-that-carry-their-fix) gives it, and its `Fix:` is the Kavach way. Each `recipes` case is a common snippet from that language, written in Kavach.

A habit gets a case only where the spec, or a conformance test, says how Kavach refuses it. Habits the spec doesn't settle yet are under [Open questions](#open-questions), not guessed. A habit that is already a conformance test or another group's usage case is linked from the language's README, not copied.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [python](python/README.md) | misuse, recipes | 26 (19 table rows) | `None`, `True`, truthiness, `append`, f-strings, `*args`, references that are copies, NumPy's names on a tensor |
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
The habits and their codes are listed once, in spec 13.6's tables "Which code a mistake gets" and "Habits from other languages". In short:

| Habit | Code | Spec |
|---|---|---|
| Every habit in 13.6's table: `var`, `let mut`, `:=`, `null`, `nil`, `None`, `undefined`, `NULL`, `;`, `&&`, `\|\|`, `!`, `===`, `++`, `? :`, `switch`, a C-style `for`, `throw`, `try { … } catch`, `async`, `await`, `class`, `extends`, `public`, `import`, `#include`, `def`, `elif`, `f"…"`, `r"…"`, `"""`, overloading; `if x = 4`; `slice`, `take`, `skip`, `reverse` | `not-kavach` | 13.6 |
| Another language's print: `console.log`, `System.out.println`, `Console.WriteLine`, `println!`, `fmt.Println`, `printf`, `println` | `not-kavach` | 1.10, 13.6 |
| A function for a method or a conversion: `len(xs)`, `str(x)`, `sorted(xs)`, `append(xs, x)` | `not-kavach` | 13.6 |
| Another language's name for a method Kavach has: `.length`, `.Count`, `.size()`, `append`, `push_back`, `strip`, `ToUpper()`, `isEmpty`, `equals` | `not-kavach` | 13.6, 14.2 |
| NumPy's names on a tensor: `ndim`, `rank()`, `size`, `clip`, `astype`, `T`, `dot`, `tolist`, `concat` | `not-kavach` | 13.6, 14.33 |
| A method Kavach has nothing like: `.iter()` | `no-method` | 13.6, 14.2 |
| A name Kavach doesn't have: `True`, `number`, `int`, `i32`, `Double`, `Long`, `listOf`, `strconv` | `unknown-name` | 1.4 |
| A condition that isn't a `Bool`; `"text" + number` | `type-mismatch` | 4.1, 13.6 |
| Separate values for one list parameter | `arguments` | 3.1 |
| A parameter changed as if it were a reference | `cannot-change` | 3.9, 6.1 |
| `"\t"`, `"{name}"`, `"$name"`, `"\(name)"` or `` `${name}` `` in text; a change inside a lambda | a warning, `check` | 1.7, 3.3 |

The compiler refuses each of these with the code the table gives.

## Open questions

The spec doesn't yet say how Kavach refuses these habits, or with which code. Cases wait for the decision.

- **Kotlin's `when`** (4.3): proposed `not-kavach`, "write `match`", as for `switch`.
- **Rust's `impl … for`, and `type Dog: Animal` with a record `Animal`** (2.8): proposed `not-kavach`, "Kavach has no inheritance: make `Animal` an interface, or give `Dog` a field of it". The compiler already gives this for `type Dog: Animal`; the spec doesn't say so.
- **C#'s `using`, and `std::cout <<`**: proposed `not-kavach`, "write `use std.x`" and "write `print`".
- **Rust's `0..`** (1.8): the spec makes it a compile error but gives no code; the compiler says `syntax`.
- **Go's `func`, Kotlin's `fun` and `val`, Rust's `::` and `vec![…]`**: no rule. Proposed `not-kavach` with the Kavach word, as for `def`.
- **A number type's range: `Int.max`, Kotlin's `Int.MAX_VALUE`, Java's `Integer.MAX_VALUE`**: already an open question in [chapter 2](../../../docs/spec/02-types/README.md).
