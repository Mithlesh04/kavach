# 13. Tooling for AI: Fewer Tokens

AI assistants now write much of the world's code, and they pay for every token they read and write. Most of those tokens are spent on **finding and reading code**, not on writing the change. Kavach's goal: an AI assistant working on a Kavach codebase uses **at least 90% fewer tokens** than on the same codebase in another language, for the same task, with the same or better correctness.

This chapter defines the tools that make that possible. They work because Kavach code describes itself: a signature already says what a function takes, returns, can fail with, can touch, and promises (3.5). An assistant rarely needs the body.

## 13.1 Where tokens go today

| Step | What an assistant does today | Kavach tool | Saves |
|---|---|---|---|
| Find code | Text search, then read whole files to understand the hits | `kavach query` (13.2) | The reading |
| Understand code | Read the file and everything it imports | `kavach outline`, `kavach context` (13.3, 13.4) | Bodies it doesn't need |
| Change code | Rewrite or diff a file, repeating surrounding lines | `kavach edit` (13.5) | Repeated context |
| Fix errors | Read long messages, guess a fix, try again | Errors with fixes (13.6) | Retries |
| Test | Write test files for each scenario | Generated tests (chapter 11) | Test code |
| Learn the language | Read docs and examples | `llms.txt` (13.8) | Most of the docs |

## 13.2 Ask the compiler, don't read files: `kavach query`

The compiler knows exactly what every name refers to. Questions get exact answers, one line per hit, with no surrounding noise:

```
kavach query callers orders.total_paid      # who calls it
kavach query callers Order.total            # a method: each call the compiler knows is of it
kavach query uses Payments                  # every function that can touch Payments
kavach query fails BankError                # every function that can fail with it
kavach query type Order                     # fields, variants, methods, invariants
kavach query type String                    # a built-in type's members
kavach query type total:12                  # a variable's type at line 12, narrowed where `is` narrows it
kavach query find refund                    # names containing "refund"
```

```
src/billing.kav:14   pub fn invoice(orders: [Order]) -> Invoice ! BillingError
src/report.kav:8     fn daily_total(day: Date) -> Decimal uses Db
```

A function can fail with `BankError` when its signature says `! BankError`, or when it says `! Error` (any error, spec 5.5) and passes one on with `try`. `fails` lists both kinds.

A text search finds the word "refund" in comments, strings and unrelated names, and the assistant then reads files to sort them out. A query finds only the definitions and real references.

`kavach query tokens --format json <files or folders>` tells tools outside an editor (a docs site's code samples) where each name comes from, as the editor colors it. It prints one JSON line per file. Each token is `[line, column, length, type, [modifiers]]`: the line counts from 0, and the column and length count UTF-16 code units, as the editor protocol does. The types and modifiers are the language server's: a module brought in with `use` is a `namespace`, and what is used through it is `imported`; a built-in method is a `method` that is `defaultLibrary`. Inside a tagged literal whose tag names a `language` the server knows (10.15), the text's parts are `keyword`, `string`, `number`, `comment` and `property` tokens. A file that doesn't compile gives its first error instead. A file inside a project brings the project's modules with it, as `kavach check` does.

```
kavach query tokens --format json src
```

```
{"file":"src/main.kav","tokens":[[3,10,6,"namespace",["imported"]],[3,17,5,"function",["imported"]]]}
{"file":"src/orders.kav","tokens":[[1,7,3,"method",["defaultLibrary"]]]}
```

## 13.3 Signatures are the summary: `kavach outline`

`kavach outline <file or module>` prints a module without function bodies: types, signatures, contracts, examples and doc comments.

```kavach
/// Sum of all paid orders.
pub fn total_paid(orders: [Order]) -> Decimal
    example total_paid([]) == 0
{ … }
```

Because Kavach signatures carry errors, capabilities and contracts, the outline is enough to call the code correctly. It is typically **5–15% of the file's tokens**.

## 13.4 Exactly the context needed: `kavach context`

```
kavach context orders.refund --budget 2000
```

Returns the full code of `orders.refund`, plus the outline (13.3) of everything it uses: the types it reads, the functions it calls, the capabilities it touches. It ranks what matters most and stops at the token budget. The code of `orders.refund` itself is always given whole: when it alone passes the budget, nothing else comes with it, and the last line names what was left out (`// left out to fit 200 tokens: Order, pay`). One call replaces the five to twenty file reads an assistant would otherwise make.

## 13.5 Edit by name, not by text: `kavach edit`

The assistant writes only the new code. It never repeats unchanged lines to place an edit:

```
kavach edit replace orders.total_paid < new_fn.kav    # replace one declaration
kavach edit add-field Order "discount: Decimal = 0"   # add a field
kavach rename Order.amount total                       # rename everywhere, safely
```

- **The name** may be as short as it is clear: `total_paid`, or with its module, `orders.total_paid`. A part is named after what holds it: a field or method `Order.amount`, a variant `Shape.Circle`, a variant's field `Shape.Circle.size`, a parameter `total_paid.orders`. When a name could be several declarations, the command lists them and changes nothing.
- **Where:** inside a project, its whole workspace (10.14), tests included. A file that is a program of its own is given last: `kavach rename total sum shop.kav`.
- **Checked before it is saved.** If the change breaks the build, nothing is written and the errors come back (13.6), with exit code 1. An error the program already had doesn't stop an `edit`, which may be there to mend it. A `rename` needs a program without errors, as it could miss a use otherwise.
- **`replace`** reads the new code from standard input and gives it the indent of the old. The old doc comment stays, unless the new code has one.
- **`add-field`** puts the field last, after the type's other fields and before its invariants and methods.
- **`rename`** finds every use through the compiler, not by text, so a parameter of the same name keeps its own:

  ```
  kavach rename Order.amount total
  ```

  ```kavach
  Order(id: 1, total: amount)          // `amount` is a parameter here
  const { total: amount } = order      // was `{ amount }`: the variable keeps its name
  ```

  An interface's or a capability's method is renamed in every type that answers it, and in the `can`, `limit`, `approve` and `uses` that name it. A new name that something else already has where the old one is used is refused, even when the program would still compile, as it could mean something else there.
- **What a rename can't see:** comments, texts, and what is outside the program. A renamed field is another key in JSON (2.12), in saved files and in other programs' requests, so in a program that uses `std.json` the command says so.

The editor's rename (13.12) works the same way, and `kavach mcp` offers all three as `kavach_edit` (13.8).

## 13.6 Errors that carry their fix

Every message has a short, machine-readable form:

```
kavach check --format json
{"file":"src/a.kav","line":3,"col":11,"severity":"error","code":"unknown-name","message":"`totl` is not defined; did you mean `total`?","fix":{"replace":"totl","with":"total","safe":false}}
```

- One line per message, with no source excerpt. `kavach check --format json --context` adds it: `"source"`, the line of code the message is about, as it is written.
- `code` says what kind of mistake it is, so a tool can act on the kind without reading the wording. The codes are stable; the wording may change.

| Code | The message says |
|---|---|
| `syntax` | The parser couldn't read the code |
| `not-kavach` | A habit from another language (`let mut`, `len(xs)`, overloading), or something Kavach has taken away (12.7), with Kavach's way (the tables below) |
| `unknown-name` | A name that isn't defined, isn't defined yet, or isn't a module; a module that doesn't exist |
| `no-field`, `no-method` | A type has no such field or method |
| `type-mismatch` | A value of the wrong type, or a type missing what is asked of it |
| `arguments` | Arguments or fields missing, extra, or not what the function takes |
| `capability` | A capability used but not listed in `uses`, `can` or `kavach.toml` (8.1) |
| `can-fail` | An error not handled with `try`, `catch` or `match`, or handled where nothing fails |
| `cannot-change` | A change to a `const` or to what isn't a variable |
| `not-covered` | A `match` that misses a case |
| `private`, `secret` | A private name used outside its module, a `pub(read)` field changed there, or a record with a private or `pub(read)` field made there (10.1); a secret value leaving, or, as a warning, a key or a password written in the program (8.7) |
| `always-fails` | A call or index that would always fail, found at compile time (7.7) |
| `operators`, `variant`, `duplicate`, `no-value`, `wrong-place` | An operator a type doesn't have, or an operator's rules (1.8, 2.16), a variant written without its type, a name declared twice or a built-in name declared again (1.15), a value from a function that gives none, something used where it doesn't go |
| `unsafe`, `gpu`, `contract`, `agent-setting`, `literal` | The rules of `unsafe` (6.4), `gpu fn` (15), contracts (7), agents' settings (8.4), and literals: a literal checker's (10.15), or a number written where only some are allowed (below) |
| `unused`, `style`, `too-long` | A name never used (a warning), a name in the wrong style (an error, 1.5), a file named as no module can be (a warning, 10.1), a file or function over its limit (12.1: a file is an error, a function a warning, by default) |
| `embedded-file` | A file or folder named by `embed`, `embed_text` or `embed_dir`, or its path, that is wrong: missing or unreadable, a file where a folder goes or the other way round, outside the package, not written as text with `/` from the package's root, or not UTF-8 (10.16) |
| `settings` | A mistake in `kavach.toml`: a section or setting that is unknown, of the wrong type or out of range, or a dependency that can't be used (10.4, 10.11, 10.12) |
| `read-once` | A stream read again after it was read (2.22) |
| `select`, `board` | The rules of `select` (9.10): its waits, patterns and arms; and what a program built for a board can't have, the `no_heap` profile's refusals (10.19) |
| `deprecated`, `never-runs`, `unwrap` | Warnings: a call to a deprecated function (12.6), code that never runs (4.7), `.unwrap()` outside `test` and `example` (2.7) |
| `check` | Any other |

**Which code a mistake gets.** Where a mistake could be read as two kinds, this table decides. The compiler, the editor and the usage tests use the same code.

A wrong number gets one of three codes. The first that fits decides:

1. **`literal`: the place takes only some numbers,** whatever their type. Examples are a channel's capacity, a count of cores, a port, a type's width, a slice's step: `on cores(0)`, `xs[::0]`. So is anything else written where a number must be known while compiling: `Bytes<len: n>`.
2. **`type-mismatch`: the number doesn't fit the type it is given as:** `const n: Int8 = 300`.
3. **`always-fails`: the number is fine, and the call, index or operator it is used in would fail each time it runs:** `Int8(300)`, `Int("two")`, `sizes[5]` of three items, `math.isqrt(-4)`.

| Mistake | Code | Example |
|---|---|---|
| An argument of the wrong type | `type-mismatch` | `half("4")` |
| An argument missing or extra, or a name no parameter has | `arguments` | `half(4, 2)` |
| A function given where its type doesn't fit: too many parameters, another type | `type-mismatch` | `memo.new(f)` with an `f` of two parameters (14.37) |
| A function that can fail given where one that can't is asked for | `can-fail` | `memo.new(load)` with `fn load(p: String) -> Text ! Error` (3.4) |
| A list, text, `Bytes` or number that may not fit the size its type gives, given with no conversion | `can-fail` | `const key: Bytes<len: 32> = data`: write `try Bytes<len: 32>(data)` (2.9) |
| A `plugin.load<T>` whose `T` isn't an interface, or has a method that can't be refused | `type-mismatch` | `plugin.load<Scoring>(…)` with a record `Scoring` (8.10) |
| A value of a function that isn't one, called | `type-mismatch` | `total(3)` where `total` is an `Int` |
| A type with no JSON schema given to `ask<T>` or `json.schema<T>` | `type-mismatch` | `ask<Bytes>`, or a record that holds itself (8.4, 2.12) |
| A stream printed or indexed, or a slice of one that counts from its end | `type-mismatch` | `print(s)`, `s[#3:]`: write `s.to_list()` (2.22) |
| The two sides of an operator of different types | `type-mismatch` | `"Total: " + 5` |
| A value that isn't a `Bool` in a condition or for `and`, `or`, `not` | `type-mismatch` | `if queue`, `not queue` (4.1) |
| An optional where its value is needed | `type-mismatch` | `xs.first() + 1` (13.12) |
| A conversion the type doesn't have | `type-mismatch` | `Int(true)` (2.1) |
| A whole number a float can't hold exactly, where a float goes | `type-mismatch` | `const big: Float = 9007199254740993` (2.1) |
| Two number types that don't mix: a variable, or what arithmetic gives, beside another type or given as one | `type-mismatch` | `cents * 1.1` for an `Int` `cents`, `const half: Float = 7 / 2`, a `Decimal` beside a `Float` (2.1) |
| A `let` or `const` set to a number with no type, used as another number type | `type-mismatch` | `let total = 0`, then `total += price` for a `Decimal` `price`: write `let total: Decimal = 0` (1.7) |
| A `Char` given to `push` on a `TextBuilder` | `type-mismatch` | `b.push('a')`: write `b.push_char('a')` (2.18) |
| An operator the type doesn't have; a number on the left of a type that keeps it on the right | `operators` | `"ab" - "b"`, `-n` on a `UInt`, `<` on dicts, `==` on a stream (2.22); `2.0 * m` on a matrix (2.16) |
| Items or a key with no order, where one is asked for | `operators` | `max_by(p => p)` on records, `<` on optionals (1.8, 14.2) |
| `x % 2 == 1` on a signed number (a warning) | `operators` | `if n % 2 == 1` (1.8) |
| `==` or `!=` on two floats worked out while running (a warning) | `operators` | `if total == 0.3` (1.8) |
| An optional error type; `fail` given `none`, or a value that may be it | `can-fail` | `fn f() -> Int ! Int?`, `fail none` (5.1) |
| `fail` in a function with no `!` | `can-fail` | `fail Empty` in `fn first(xs: [Int]) -> Int` |
| A function with `inout` parameters used as a value | `wrong-place` | `const f = grow` (3.9) |
| A number literal outside its type's range, or with more digits than its type holds | `type-mismatch` | `const n: Int8 = 300` (2.1) |
| A conversion of a known value that doesn't fit, or of written text that can't be read | `always-fails` | `Int8(300)`, `Int("two")` (2.1) |
| A list whose items have no order sorted, or asked for its `min` or `max` | `operators` | `[{"a": 1}].sort()` (1.8) |
| Two values that hold a function compared | `operators` | `button_a == button_b` (1.8) |
| A pattern that may not match in `const`, `let`, `for` or `if let`; a record pattern by its type's name inside a list pattern | `wrong-place` | `const Shape.Circle(r) = s` (1.12) |
| A pattern that takes apart another kind of value than it is given | `type-mismatch` | `for [a] in [1, 2]`, `const (x, y) = 3` (1.12) |
| `...rest` before another item of a pattern | `syntax` | `const [...rest, last] = xs` (1.12) |
| A module constant read by one written above it, or by itself | `unknown-name` | `const a = b + 1` above `const b = 2` (1.13) |
| A module constant that holds a stream, or a value with one in it | `wrong-place` | `const names: Stream<String> = ["Anna"]` (1.13) |
| A variable set twice in one tuple assignment | `duplicate` | `(a, a) = (1, 2)` (1.14) |
| An `if`, `match` or `select` whose value is used, with a branch that gives none: an assignment, or a call that returns nothing | `no-value` | `const n = match k { 1 => 5, _ => total = k }` (4.3) |
| A `break` or `continue` with no loop around it | `wrong-place` | `xs.map(x => { break })` (4.6) |
| A label that names no loop around it; a loop's label used again inside it | `unknown-name`; `duplicate` | `break rows` outside `rows:` (4.6) |
| A label or `on` before a `for` in a list literal | `wrong-place` | `[on cores for x in xs { x }]` (2.2) |
| A method that changes its value called through `?.` | `wrong-place` | `groups.get("a")?.push(1)` (2.7) |
| An `extend` whose method the type has already | `duplicate` | `extend String { fn upper(self) … }` (2.5) |
| A method an `extend` adds in a module this file doesn't use | `no-method` | `"a".shout()` with no `use words` (2.5) |
| A frozen value changed; a fixed-length list given or losing an item | `cannot-change` | `limits["cpu"] = 4` (2.20), `v.push(4.0)` on a `[Float]<len: 3>` (2.2) |
| A key given to `unfreeze` of a value with none, or left out for a sealed one | `arguments` | `limits.unfreeze(key: k)` (2.20) |
| `fail` with a value that isn't of the function's error type; a `catch` handler that gives a value of another type | `type-mismatch` | `fail 3` in `fn f() ! AgeError` (5.1) |
| A count of cores or threads below 1; a GPU's number or a tensor's axis below 0 | `literal` | `on cores(0)` (4.9), `on gpu(-1)` (15.6), `t.sum(axis: -1)` (14.33) |
| A `Shared`, or a value that holds one, as a module constant | `wrong-place` | `const m = memo.new(f)` (1.13) |
| An `extend` of a list, dict, set or ring of one written item type | `wrong-place` | `extend [Int] { … }`: write `extend<T> [T]` (2.5) |
| A `Columns` type with a field it can't hold, or with `Drop`; `Columns` in an `extend` | `type-mismatch`; `wrong-place` | `type Named: Columns` with a `String` field; `extend P: Columns` (2.26) |
| A type, interface, capability or agent used as a value | `wrong-place` | `const b = Buyer()` where `Buyer` is an agent: write `Buyer.start()` (8.8) |
| An agent's clause, or a test's `with`, written another way | `syntax`; `not-kavach` for another framework's word | `can [Ai, Shop.refund]`: write `can Ai, Shop.refund`; `handle check(…)`: write `on check(…)` (8.3) |
| A model given by its name alone | `type-mismatch` | `model "claude-opus-5-5"`: write `model Model(name: "claude-opus-5-5")` (8.4) |
| `deprecated` before anything but a `fn` | `wrong-place` | `deprecated "…"` before a `const` (12.6) |
| `with X = real` on a capability other than `Ai` and `Env` | `arguments` | `with Window = real` (11.8) |
| `try` in a function whose error type doesn't hold the call's error | `can-fail` | `try load()` of a `LoadError` in `fn f() ! SaveError` (5.2) |
| A variant the value's union doesn't have, or of another union, in a `catch` or `match` | `unknown-name`, `type-mismatch` | `Status.Late`; `SaveError.Full` on a `LoadError` (2.6) |
| A method used as a value, without its `()` | `no-field` | `id.version`: write `id.version()` |
| A function in a contract that uses a capability | `contract` | `ensure shown(result)` where `shown` prints (7.5) |
| A `fn` declared inside a function's body | `wrong-place` | `fn main() { fn double(n: Int) -> Int { n * 2 } }`: write `const double = (n: Int) => n * 2`, or move `fn double` to the top of the file (3.1) |
| A type's width out of 1 to 65,535, or a range that holds no value | `literal` | `Int<bits: 70_000>`, `Int<range: 5..5>` (2.1) |
| A type's number without its name, or missing | `arguments` | `Grid<Float, 2, 3>`, `Grid<Float>`: write `Grid<Float, rows: 2, cols: 3>` (2.9) |
| A type's number known only while running | `literal` | `Bytes<len: n>` with `n` a `let` or a parameter (2.9) |
| A `Decimal`'s `digits` or `places` out of its range (a maintainer's choice, 2026-12-10) | `check` | `Decimal<digits: 80_000, places: 2>`, `Decimal<digits: 2, places: 3>` (2.1) |
| A size known while compiling given to `capacity`; a limit past 4,294,967,294 | `literal` | `List.capacity(5)`, `[Int]<max: 5_000_000_000>` (2.2) |
| A channel capacity of 0 or less, written or a constant | `literal` | `Channel<Int>(capacity: 0)` (9.4) |
| A fraction before a `Duration`'s unit | `literal` | `1.5.seconds`: write `1500.ms` (14.4) |
| A `Model`'s `max_tokens` or `retries` out of its range | `literal` | `max_tokens: 200_000` (8.4) |
| A port out of 1 to 65535 in `uses Net(…)` | `literal` | `uses Net(port: 70_000)` (8.1) |
| Some of a capability's methods with a body and some without; a `self` in one with a body | `capability` | `fn send(to: String) ! EmailError { … }` beside `fn check(to: String) ! EmailError` (8.2) |
| A contract or an `example` on a capability's method | `contract` | `require to != ""` on `Email.send` (8.2, 7.8) |
| A host, port or folder in `uses` that isn't written as plain text or a number | `capability` | `uses Net(host: h)` (8.1) |
| A written slice step of 0 | `literal` | `xs[::0]` (2.19) |
| A written index past a `Bytes<len: n>` | `always-fails` | `key[32]` (2.13) |
| A typed constant whose value overflows | `always-fails` | `const big: Int = 9223372036854775807 + 1` |
| A loop over `0..=xs.len()` that reads `xs[i]` (a warning) | `always-fails` | `for i in 0..=xs.len()` (4.4) |
| A written negative index | `not-kavach` | `xs[-1]`: write `xs[#1]` (2.19) |
| `=` in a condition | `not-kavach` | `if x = 4`: write `==` (4.1) |
| Something Kavach has taken away | `not-kavach` | `Int.parse(text)`: write `Int(text)` (12.7) |
| A copy of an item or a field, changed and never read again (a warning) | `check` | `let t = todos[0]`, then `t.done = true`: write `todos[0].done = true` (6.1) |
| A task given back by the lambda that spawned it; a task nobody waits for, stopped at its first wait (a warning) | `check` | `ids.map(id => spawn load(id))` (9.2) |
| An `is` check that is always true (a warning) | `check` | `n is Int` where `n` is an `Int` (2.15) |
| A `pub(read)` field changed outside its type's module: assigned, changed in place, passed `inout` or set with `with` | `private` | `a.balance = 100`, `a.history.push(3)` (10.1) |
| A record with a private or `pub(read)` field made outside its type's module | `private` | `bank.Account(balance: 1, …)`: call a `pub fn` of `bank` that makes one (10.1) |
| A `select` arm whose wait isn't `take()` or `put(v)`; a `select` with no wait, two `after`s or two `else`s; an `else` with no `Taken.Item(…)` arm; a pattern that may not match; a pattern on a `put` | `select` | `select { r.try_take() => … }` (9.10) |
| A value, call or capability a board doesn't have, in a project built for a board | `board` | `xs.push(4)` on a list without a `max` (10.19) |
| A contract in the wrong place: `require` or `ensure` in a body, `invariant` in a function or before a field, a clause out of order around a `require` or `ensure`, a contract or an `example` on a method with no body | `contract` | `ensure` before `uses` (7.8) |

**Habits from other languages.** Each is a `not-kavach` error whose message names Kavach's way. A word is refused only where it is the habit: `public fn` is refused, and a variable named `public` or `console` is the program's own.

| Habit | Written | Kavach's way |
|---|---|---|
| `var`, `let mut`, `:=` | `var n = 0`, `n := 0` | `let n = 0` (1.4) |
| `null`, `nil`, `None`, `undefined`, `NULL` | `return null` | `none` (2.7) |
| `;` at the end of a statement | `n += 1;` | `n += 1` (1.1) |
| `&&`, `\|\|`, `!`, `===`, `!==` | `a === b` | `and`, `or`, `not`, `==`, `!=` (1.8) |
| `++`, `--` | `count++` | `count += 1` (1.8) |
| `? :` | `ok ? "yes" : "no"` | `if ok { "yes" } else { "no" }` (4.1) |
| `switch`, `case` | `switch day { case 1: … }` | `match day { 1 => … }` (4.3) |
| A C-style `for` | `for (i = 0; i < n; i++)` | `for i in 0..n` (4.4) |
| A loop's names with no brackets, `of` | `for k, v in d`, `for i, x in enumerate(xs)`, `for (const x of xs)` | `for (k, v) in d`, `for (i, x) in xs.enumerate()`, `for x in xs` (4.4) |
| A block after a `:`, `do` | `for x in xs:` | `for x in xs { … }`, `while true { … }` (4.4, 4.5) |
| `throw`, `raise`, `try { … } catch`, `except`, `finally` | `throw Empty` | `fail Empty`, and `catch` after the call (5) |
| `defer`, `with open(…)` | `defer f.close()` | nothing: a file closes by itself (6.1); `fs.read_text(path)` (14.3) |
| `yield`, `global`, `@name` over a function | `yield 1`, `global count`, `@cache` | a list, or a channel's `Receiver` (2.22, 9.4); an `inout` parameter (3.9); the function's own code |
| `case`, `default` and `when` in a `match` | `case 1: …`, `default: …`, `n when n > 2` | `1 => …`, `_ => …`, `n if n > 2` (4.3) |
| `Some`, `Ok`, `Err`, `?` and `!` after a value | `Some(5)`, `Ok(x)`, `Int(text)?`, `name!` | `5`, `x`, `try Int(text)`, `name ?? "nobody"` (2.7, 5) |
| Another language's range | `0..<3`, `0...3`, `1 to 3`, `0..10 step 2`, `xs[..2]` | `0..3`, `0..=3`, `1..=3`, `(0..10)[::2]`, `xs[:2]` (1.8, 2.19) |
| A record in braces | `Point { x: 1 }` | `Point(x: 1)` (2.4) |
| `extends`, `implements`, references, any number of arguments | `<T extends Number>`, `x: &mut Int`, `*args`, `limit?: Int` | `<T: Number>` (2.9), `inout x: Int` (3.9), `args: [Int]`, `limit: Int? = none` (3.2) |
| Several names or values with no parentheses | `let a, b = 1, 2`, `print "hi"`, `a = b = 2` | `let (a, b) = (1, 2)` (1.14), `print("hi")`, one line for each (1.4) |
| `...`, `<>`, `not in`, `typeof` | `[...xs, 3]`, `P(...p, b: 3)`, `a <> b`, `x not in xs`, `typeof x` | `xs + [3]`, `p with { b: 3 }`, `!=`, `not xs.contains(x)`, `x is Int` (1.8, 2.2, 2.4, 2.15) |
| Another language's lambda | `(x) -> x * 2`, `fn(x: Int) { … }`, `xs.map { it * 2 }` | `x => x * 2`, `xs.map(x => x * 2)` (3.3) |
| A conversion before the value, a message in an `assert` | `(Int) x`, `x as Int`, `assert ok, "bad"` | `Int(x)` (2.1), `assert ok` (11.8) |
| `async`, `await` | `await load()` | `load()`: any function can wait; `spawn` and `.wait()` run work at once (9) |
| `class`, `extends`, `struct` | `class Dog extends Pet` | `type Dog { … }`, and an interface (2.4, 2.8) |
| `enum` | `enum Color { Red, Green }` | `type Color = Red \| Green` (2.6) |
| `new`, `instanceof` | `new User()`, `x instanceof Circle` | `User(name: "Anna")` (2.4), `x is Circle` (2.15) |
| `while let`, `&self` | `while let x = xs.pop() { … }`, `fn len(&self)` | `while true { if let x = xs.pop() { … } else { break } }` (4.2, 4.5), `self` or `inout self` (2.5) |
| a format in a template | `` `{price:.2f}` `` | `` `{price.text(places: 2)}` `` (14.2) |
| collections by other names | `HashMap<String, Int>()`, `Vec`, `Queue`, `a \| b` on sets | `{:}`, `[]`, `a.union(b)` (2.2, 14.2) |
| fields after `is` | `m is Msg.Text(body)` | `m is Msg.Text`, and `match m { Msg.Text(body) => … }` (2.15, 4.3) |
| a block of tasks | `parallel { f(1) }` | `spawn f(1)` (9.1), `xs.parallel_map(f)` (9.3) |
| a tool of an agent | `tool search(q: String)` | a method of a `capability`, and a `can` line (8.2, 8.3) |
| Another language's type | `string`, `number`, `int`, `any`, `string[]`, `Map<string, number>`, `list[str]`, `string \| null` | `String`, `Float`, `Int`, `String \| Int`, `[String]`, `{String: Float}`, `[String]`, `String?` (2) |
| `public`, `private`, `export` | `export fn total()` | `pub fn total()`; the rest is private (10.1) |
| `import`, `from … import`, `#include`, `require` of a file | `from maths import add` | `use maths.{add}` (10.2) |
| `mod`; a path from the file's own folder; every name at once | `mod orders`, `use ./orders`, `use orders.*` | `use orders`, `use orders.{total}` (10.1, 10.2) |
| `del`, `delete` | `del xs[0]`, `delete ages["anna"]` | `xs.remove(0)`, `ages.remove("anna")` (2.2) |
| `def`, `function`, `func`, `lambda`, `elif` | `function total(xs)`, `lambda x: x + 1` | `fn total(xs: [Int]) -> Int`, `x => x + 1`, `else if` (3.1, 3.3, 4.1) |
| `=` after an argument's name | `print("a", end="")` | `print("a", end: "")` (3.2) |
| Another language's print | `console.log(x)`, `System.out.println(x)`, `Console.WriteLine(x)`, `println!("{}", x)`, `fmt.Println(x)`, `printf("%d", x)`, `println(x)` | `print(x)` (1.10) |
| A dict in brackets, `{}` kept in a variable | `["Anna": 31]`, `[:]`, `let counts = {}` | `{"Anna": 31}`, `{:}` (2.2) |
| A function for what is a method or a conversion | `len(xs)`, `sorted(xs)`, `reversed(xs)`, `abs(x)`, `min(a, b)`, `append(xs, x)`, `str(x)`, `int(x)` | `xs.len()`, `xs.sort()`, `xs[::-1]`, `x.abs()`, `a.min(b)`, `xs.push(x)`, `String(x)`, `Int(x)` |
| A function or object everyone knows from JavaScript or Python | `input()`, `parseInt(s)`, `range(3)`, `sum(xs)`, `enumerate(xs)`, `setTimeout(f, 100)`, `fetch(url)`, `open(path)`, `Math.round(x)`, `JSON.parse(s)`, `process.env`, `this.name` | `io.read_line()`, `Int(s) catch 0`, `0..3`, `xs.sum(x => x)`, `xs.enumerate()`, `time.sleep(100.ms)`, `http.get(url)`, `fs.read_text(path)`, `math.round(x)`, `json.parse(s)`, `env("PORT")`, `self.name`, with the `use` each needs |
| A name another language's library has: a module, a function, a constant, a method or a field | `use std.env`, `process.exec("ls")`, `math.PI`, `r.status_code`, `now.isoformat()`, `Mutex(0)`, `thread.spawn(f)` | `env("PORT")` with no `use`, `process.run("ls", [])`, `math.pi`, `r.status`, `now.iso()`, `Shared(0)`, `spawn f()` |
| Text or a list times a number | `"-" * 20`, `[0] * 5` | `"-".repeat(20)`, `(0..5).map(_ => 0)` |
| Another language's operator | `a xor b`, `7 div 2`, `7 mod 2`, `x >>> 2`, `"%d items" % n` | `a != b`, `7 / 2`, `7 % 2`, `x >> 2` (1.8), `` `{n} items` `` (1.7) |
| `abstract class`, `data class`, `sealed interface`; `else:` | `abstract class Shape`, `data class Order` | `interface Shape { … }` (2.8), `type Order { … }` (2.4), `} else { … }` (4.1) |
| Another language's form for what can fail | `-> Int throws Error`, `Result<Int, Error>`, `catch (err) { … }`, `load() else { … }` | `-> Int ! Error`, `catch err => { … }` (5.1, 5.3) |
| A function's type without `fn`; fields in braces in a pattern; `else =>`, or `,` or `or` between patterns, in a `match` | `(Int) -> Int`, `Square { s } => s`, `else => 0`, `1, 2 => 0` | `fn(Int) -> Int` (3.4), `Square(s) => s` (2.6), `_ => 0`, `1 \| 2 => 0` (4.3) |
| `for { … }`, `repeat`; a module's path with `::` or in quotes | `repeat 3 { … }`, `use std::fs` | `while true { … }`, `for _ in 0..3 { … }` (4.4, 4.5), `use std.fs` (10.2) |
| f-strings, `r"…"`, `"""`, `\"` in quotes, text in single quotes | `f"{n} cups"`, `"\"hi\""`, `'hi'` | `` `{n} cups` ``, `` `"hi"` ``, `"hi"` (1.7) |
| `#` before a comment | `# note` | `// note` (1.2) |
| Overloading | a second `fn area` | another name, or a default argument (3.2) |

Another language's name for a method is `not-kavach` too, when Kavach has a method or form for the same job and the message names it (14.2): `append`, `add` and `push_back` name `push`; `splice` names `remove_many`, `remove` and `insert`, and `removeAt` names `remove` (2.2); `length`, `size` and `Count` name `len()`; `ToUpper`, `toUpperCase`, `uppercase`, `uppercased` and `to_uppercase` name `upper()`, and the same for `lower()`; `strip` names `trim()`; `padStart` and `padEnd` name `pad_left` and `pad_right`; `toString` names `String(x)`; `isEmpty` names `is_empty()`; `equals` names `==`; `reduce` names `fold`; `slice`, `take`, `skip` and `reverse` name a slice (2.19); and so on for the names 14.2 lists. A name with no such method is `no-method` or `no-field`.

```kavach
let queue = ["Anna"]
let served = 0
queue.append("Liam")        // error: not-kavach: a list's `append` is `push`: write `queue.push("Liam")`
print(queue.length)         // error: not-kavach: write `queue.len()`
served++                    // error: not-kavach: write `served += 1`
print(queue.iter())         // error: no-method: a list has no method `iter`
```

- When the compiler knows the fix (a typo, a missing `-> Int`, `const` that should be `let`, a missing `try`), the message includes it as an edit: the text to replace, what goes there, and whether it is `safe`. `kavach fix` applies every safe fix at once; a typo's closest name may not be the one meant, so that fix isn't safe.
- A message about a type that doesn't fit ends with what to write, where that is known, with the program's own names: `json.of(todo)` where a `Json` goes, `n ?? ""` or `if let value = n { … }` for a value that may be `none`, `people.sort_by(a => a.age)` for `people.sort((a, b) => a.age - b.age)`.
- A name's "never used" warning isn't shown on a line that has an error: most often the error is why.
- The same messages are shown to people in the friendly form (with the caret under the problem).
- A file with syntax errors gets only those. The later checks would report on code the parser couldn't read: a string left open turns the lines after it into text, so a name or a function length found there would mislead whoever fixes the first error, person or AI.

## 13.7 Less to write

The language itself keeps code short without making it cryptic: inferred local types (2.10), no semicolons (1.1), named arguments with defaults (3.2), `.field` lambdas (3.3), `with` for updates (2.4), one-line contracts (7), and tests generated from them (11). The token benchmark (13.10) measures how many tokens the same program takes in Kavach and in other languages.

## 13.8 One guide and one server for every AI tool

- **`llms.txt`:** a compact guide to the whole language, generated from this spec, under 4,000 tokens. An assistant reads it once instead of the full spec.
- **`kavach mcp`:** a Model Context Protocol server exposing `query`, `outline`, `context`, `check`, `test`, `run` and `edit` (13.5) as tools, so any AI assistant can use them directly. It runs locally; code never leaves the machine. A `run` or `test` that is still going after 30 seconds, or the call's own `time_limit`, is stopped at its next loop round or call, with exit code 124, and the answer says so: a model's code that never ends must not hold the server.

## 13.9 Always ready: the index

In a project (10.3), `kavach query` and `kavach context` keep an index of the program in `.kavach/index`, at the project's root. Later calls answer from it without checking the program again.

```
cd my-app
kavach query find refund          # checks the project once and writes .kavach/index
kavach query callers refund       # answers from the index
kavach context orders.refund      # so does this
```

- **No file needed.** Inside a project, `query` and `context` work on the whole project when no file is given, like `run` and `check` (10.5). Paths in answers are relative to the current folder.
- **What it holds:** each file of the program with a hash of its text; every declaration with its module, file, line, signature, outline (13.3) and code, the capabilities it uses and the error type it can fail with; and every reference from the program's code, with the declaration it names and the function it is in. Everything `query` and `context` answer comes from it.
- **Always correct:** before answering, a tool compares the hashes of the project's files (and of `kavach.toml`) with the index. If a file was added, removed or changed, it checks the program again and rewrites the index. A program with errors gets no index: the tool shows the errors instead.
- **Only a cache:** deleting `.kavach/index` changes no answer, only how fast it comes. Its format belongs to the compiler and may change with any version.
- **Names with a module:** `orders.refund` is `refund` in the module `orders` (10.1); `Order.total` is the method `total` of `Order`; `orders.Order.total` is both. A plain name that several modules declare is an error for `context`, which lists the full names to choose from.
- A single file outside a project has no index: it is checked on every call.

## 13.10 Measuring it

*Not built yet.* The benchmark arrives in Phase 3 (13.11).

The claim must be measured, not assumed. `benchmarks/tokens/` will hold realistic tasks done by an AI agent twice: once with plain file tools (read, search, write) and once with the Kavach tools.

| Task | Example |
|---|---|
| Find and change | Find every caller of a function and add a parameter |
| Extend | Add a field to a record and use it in two places |
| Fix | Fix a compile error in a large module |
| Feature | Add a small feature, with tests |

For each task the benchmark records input and output tokens, and whether the result is correct. The target is a **90% reduction on finding and editing tasks**. Results are published, including the tasks where the target is not reached.

## 13.11 When each part arrives

| Phase | Tools |
|---|---|
| 1 | `kavach outline`, `kavach query`, `--format json` messages (**done for single files**, [tools/ai](../../tools/ai/README.md)) |
| 2 | `kavach context`, `kavach mcp`, `llms.txt`, the index (**done**), fixes in messages, refreshing the index as files change |
| 3 | `kavach edit` and `rename` (**done**), the published token benchmark |

## 13.12 Mistakes shown while you type: the language server

`kavach lsp` (10.5) shows every error and warning `kavach check` gives, as the code is typed, before it is saved. The words and places are the same. Each diagnostic carries its code (13.6), so an editor or an AI tool acts on the kind of mistake.

So mistakes that would otherwise show up only in a test or in production show up in the editor:

| Mistake | Spec | The editor shows | Quick fix |
|---|---|---|---|
| A call whose known arguments break a `require`; a known result that breaks an `ensure` | 7.7 | an error at the call or the result | none: the code or the contract is wrong |
| `.unwrap()` on a value known to be `none` | 1.8 | an error | none: handle `none` |
| `.unwrap()` outside `test` and `example` | 2.7 | a warning | `x ?? panic("…")`, to say why it can't be `none` |
| `none`, or an optional, where a value is needed | 2.7 | a type error | none |
| Arithmetic whose known values overflow, or divide by zero; an index past a known list's end | 1.8 | an error | none |
| A `Drop` value given to `_` | 6.1 | a warning: it drops at once | name it `_guard` |
| A capability used but not listed | 8.1 | an error | add it to `uses`, or write the `uses` of a `pub` function |
| A tagged literal its tag's checker rejects | 10.15 | an error or a warning, from the checker | the checker's `fix`, when it gives one |

```kavach
type Guard: Drop {
    name: String

    fn drop(self) {
        print(`released {self.name}`)
    }
}

fn work() {
    const _ = Guard(name: "data")   // warning: `_` names nothing, so this value drops here …
    print("working")                // quick fix: `const _guard = Guard(name: "data")`
}
```

- **Quick fixes.** Where the message names one change, the editor offers it. A fix with one right answer, such as adding `Fs` to `uses`, is also what `kavach fix` applies. A fix that changes what the code does, or leaves something to write, is offered only: naming a `_` value `_guard` changes when it drops, `?? panic("…")` waits for its reason, and a mixed list given its type (2.6) may have been a typo.
- **Offers with no message.** On the first line of a function declared `-> Int` whose every value has one range type (2.1), the editor offers to write it: `-> Int<range: 1..=5>`. Callers then know the limit. Nothing is reported, and `kavach fix` leaves it: what a function promises is its author's choice ([decision 0269](../decisions/0269-a-range-fits-its-base-type.md)).
- **Checked file by file.** Opening a file checks the whole program. After that, an edit that changes only what is inside the bodies of functions, methods and tests checks that file alone: the other files are read for their declarations, and for the bodies the file can reach through its calls or that name what it declares. So in a big project, a change inside a function doesn't check every other function again. The other files keep the messages they had.
- An edit that changes a declaration (a signature, a type, a `use`, a constant, or the lines between items), a file opened, or a file saved checks the whole program again, and every file's messages are shown anew. Until then, a file that only another file's body change affects (a `pub` function no longer used anywhere) shows its old messages.
- A program whose tags' checkers or models' providers run while it is checked (10.15, 8.4) is checked whole, as their code may be anywhere.
- A file never saved yet has no folder, so no project and no `kavach.toml`: it is checked alone, with the default settings.
- **A crash is not the end.** The server checks as deep a program as `kavach check` does. A check that crashes all the same is a bug in Kavach: the file shows one error on its first line, saying so, and the server goes on answering.

## 13.13 Places: read and change any part

*Built: `read`, `count`, `edit`, and what 13.2 to 13.5 describe. The rest is not built yet* ([decision 0333](../decisions/0333-places-for-ai-tools.md)). A **place** names a part of a program, the same way in every command:

| Place | Means |
|---|---|
| `orders.total_paid`, `Order.amount` | A declaration, named as in 13.5, with its doc comment |
| `orders.total_paid/doc`, `/sig`, `/body` | Its doc comment, its signature with contracts and examples, or its body |
| `orders:41`, `orders:40-80` | Lines of a module, from 1, both ends included |
| `src/orders.kav:40-80` | The same, by the file's path from the current folder |
| `orders`, `src/orders.kav`, `src/shop` | A whole file, or a folder with everything in it |

A name that fits several places is an error that lists them. So is a line past the file's end, which says how many lines there are.

- **A name may be as short as it is clear,** as in 13.5. A whole name wins over the end of another: `orders.total` is that one, also when there is a `shop.orders.total`. A name that is a file's and a declaration's is an error too: write the file's path, or the declaration with its module. A parameter is named with its function: `total_paid.orders`.
- **A field, a variant or a parameter** is its whole lines, with its doc comment.
- **`/body`** has its braces. A type's is its fields and methods.
- **A test file** is `orders.test`. Outside a project, a file's module is its name.

**`kavach read <place>…`** (`kv r`) prints each place under a line with its module, its lines and a **mark**:

```
kavach read orders.total_paid cart:3
```

```
orders:12-14#a3f1
/// Sum of all paid orders.
pub fn total_paid(orders: [Order]) -> Decimal {
    orders.filter(.is_paid()).sum(.amount)
}
cart:3#07be
const limit = 10
```

A place that starts or ends inside a line has no mark: those lines hold more than was shown.

**`kavach count <place>…`** (`kv n`) prints lines of code, of comments and blank, one row for each place. A folder gives a row for each file and one for the whole. A line with code and a comment is code.

**`kavach edit replace|before|after|delete <place>`** (`kv e`) changes a place. The new code is on standard input; `delete` takes none.

- **A place by lines needs its mark,** `orders:40-80#a3f1`: four digits made from the lines' text. When the lines have changed since they were read, nothing is written, and the answer shows them as they are now. A place by name needs none. Code for lines goes in as it is given; code for a declaration gets its indent.
- **`replace` of a file that isn't there** makes it, with its folders.
- **`replace` of a declaration** follows 13.5: its doc comment stays, unless the new code has one, and the new code declares the same name. A field, a variant or a parameter with other code on its line is changed through what holds it, or through its lines.
- **`before` and `after`** put the code on lines of its own, with a blank line where declarations need one. A comment put before a declaration goes right above it.
- **It is checked as in 13.5:** a change that adds an error to the program isn't saved. Mending a syntax error may uncover others that it hid: they don't stop the change, and the answer says how many errors are left.
- **The answer is one line** with the new place and mark: `saved orders:40-83#91bc`.
- **Several changes in one call:** `kavach edit -` reads them from standard input, each after a line `>>> replace orders.total_paid`. The last line is `>>> end`: without it the input may be cut off, and nothing is saved. Lines are counted as they were before the call. All are saved, or none.

**`kavach query`** (`kv q`) finds more:

- `find` (`kv f`) also gives variables, constants and tests, each with its first and last line. `--comments` looks in the text of comments instead.
- `callers` (`kv u`) also gives each use of a field, by name and as a named argument.
- A list stops after 50 hits and says how many are left; `--all` gives them all.

**`kavach move <from> <to>`** (`kv mv`) moves or renames a file, a folder or a declaration. Every `use`, every name written through the module, the `[architecture]` rules and the files `kavach.toml` names follow. **`kavach delete <file or folder>`** (`kv rm`) is refused while something outside it uses it, and lists those uses.

These rules hold for every command that writes:

- Only files in the project's folder are changed, never through a link that leads out of it, and never those of a dependency.
- Several files are saved together or not at all, also when the command is killed while it saves them: what they held is written to `.kavach/undo.json` first, and the next `kavach` command in the project puts it back and says so. A file that somebody changed since keeps that change. No file is ever half written.
- Commands that save take turns. A file that changed while the change was checked is not overwritten: the command says to read it again.
- `--dry-run` shows the change and saves nothing.

**Code with errors, or outside its project,** is still answered by `read`, `count`, `outline` and `query find`, from its syntax alone; a last line says so. `query callers`, `move` and `delete` need every name's meaning, so they show the errors instead.

`kavach mcp` offers these commands through one tool, `kavach`, that takes the short form as text, and the new code beside it.

## Open questions

- Output format of `query`, `outline` and `context`: plain text (fewest tokens) or JSON (easiest to parse)? Possibly both, with text as the default.
- Which tokenizer to count with in the benchmark, since each AI model counts tokens differently.
- Should `context` also include the generated test cases of a function, so an assistant sees its behaviour without reading the body?
- Refreshing the index (13.9) as files change, from the language server or `kavach check --watch`, and only for the files that changed. Today one changed file means checking the whole program again on the next call.
- Checking file by file (13.12) is for a maintainer's review: a saved file, or a declaration changed, checks the whole program; a body changed checks its file against the others' declarations and the bodies it reaches. A finer rule, by function, would need the checker to keep its work between checks.
- For a maintainer's review (13.6, 2026-12-10, asked by the Swarm test corpus): changing a `pub(read)` field outside its module, and making a record with one there, are `private`, not `cannot-change`: the fix is the same as for a private name, a `pub fn` of the type's module, while `cannot-change`'s is to make the name a variable.
